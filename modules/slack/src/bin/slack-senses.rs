//! slack-senses GATEWAY TOKEN [PACE]
//!
//! What cells sense of Slack, for a machine that holds no Slack sign-in
//! of its own and is lent only a token for a tool gateway, as a cloud
//! machine is: each round asks the realm's mycelium node which units of
//! Slack its cells want, reads them through the gateway at GATEWAY with
//! the token the file TOKEN holds, and hands the node what each holds,
//! by every rule slack-unreads reads for cells by on the person's own
//! machine (lib's `sense`, `gateway`). PACE, in milliseconds, is half a
//! minute, as slack-unreads' rounds are, since the rests those rules
//! keep are counted in rounds, unless a test names a quicker one.
//!
//! It reads nothing of the person's own: no unreads, no messages
//! waiting on them, and so of `mentions` nothing, which only their own
//! machine counts; and what waits is never said here as none waiting.
//! Nor does it say Slack's receptor, which is that machine's. A
//! conversation is read as a channel only on Slack's word, as there,
//! and nothing tells a direct message by a list of the person's. One
//! Slack says is direct is read for the cell that names it, as a
//! channel is, and told as direct, since the token read with is the
//! machine's, which its cells read Slack with themselves (`direct.rs`).
//!
//! The token is read from its file at each ask, so one lent anew is
//! taken without a restart; while none is lent, nothing is asked of the
//! gateway or of the node, said once until one is. It takes its
//! settings from the machine as slack-unreads does (`MYCELIUM`,
//! `MYCELIUM_REALM`, `SLACK_SENSE_WORKSPACE`), and must be told the
//! workspace's id (`SLACK_SENSE_TEAM`), which it has no sign-in to learn
//! from. It takes the shape every command of ours does
//! (docs/commands.md), through the terminal kit, and writes nothing to
//! stdout but its journal.

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Duration;

use slack_people::sense::{Listed, Sense};
use slack_people::unreads::{Said, State};
use slack_people::{Account, Slack};
use terminal_kit::{Exit, Failure, Help};

/// How often the node is asked what its cells want, unless a test says
/// otherwise: slack-unreads' own round.
const EVERY: Duration = Duration::from_secs(30);

fn help() -> Help {
    Help::new(
        "slack-senses",
        "what cells sense of Slack, read through a tool gateway",
    )
    .command(
        "GATEWAY TOKEN [PACE]",
        "reads cells' units of Slack through GATEWAY with the token in TOKEN",
    )
    .example(
        "slack-senses https://gateway.example/mcp /run/gateway/token",
        "reads for the node's cells, as its unit does",
    )
}

fn main() -> std::process::ExitCode {
    terminal_kit::main(&help(), env!("CARGO_PKG_VERSION"), |context| {
        let (gateway, token, pace) = match context.args.as_slice() {
            [gateway, token] => (gateway, token, None),
            [gateway, token, pace] => (gateway, token, Some(pace)),
            _ => {
                return Err(Failure::new(
                    Exit::Usage,
                    "slack-senses takes GATEWAY and TOKEN, then PACE",
                )
                .try_this("slack-senses --help"));
            }
        };
        let every = match pace {
            Some(pace) => Duration::from_millis(pace.parse().map_err(|_| {
                Failure::new(Exit::Usage, format!("PACE is milliseconds, not {pace}"))
                    .try_this("slack-senses --help")
            })?),
            None => EVERY,
        };
        let team = std::env::var("SLACK_SENSE_TEAM").ok();
        let (Some(sense), Some(team)) = (Sense::from_env(), team) else {
            return Err(Failure::new(
                Exit::Config,
                "the machine doesn't declare a mycelium, a realm, the workspace's word and \
                 its id (SLACK_SENSE_TEAM) whole, so nothing is read for cells",
            ));
        };
        sense_through(sense.lent(), &team, gateway, Path::new(token), every);
        Ok(())
    })
}

/// Reads for cells through the gateway at `gateway`, a round each
/// `every`, as the person signed in to the workspace `team`, until it
/// is stopped.
fn sense_through(mut sense: Sense, team: &str, gateway: &str, token: &Path, every: Duration) {
    let slack = Slack::through_gateway(gateway, token);
    // Who the reading is for is the gateway's to know by its token, so
    // no id of theirs is held here, and none of their own is read.
    let account = Account {
        token: String::new(),
        cookie: String::new(),
        team: team.to_owned(),
        user: String::new(),
    };
    // Nothing of theirs is read, so nothing waits on them here and no
    // list says what is direct: each conversation is asked what it is.
    let said = Said {
        state: State::Ok,
        conversations: Vec::new(),
        recent: Vec::new(),
        messages: Vec::new(),
        marks: Vec::new(),
        seen: Vec::new(),
        whole: false,
    };
    let listed = Listed::new(BTreeSet::new());
    let mut unlent = false;
    loop {
        let missing = unlent_because(token);
        match &missing {
            None => {
                if unlent {
                    eprintln!(
                        "<5>a token for the gateway is lent in {} again",
                        token.display()
                    );
                }
                sense.round(&slack, &account, &said, &listed, &mut std::io::stderr());
            }
            Some(why) if !unlent => eprintln!(
                "<4>no token for the gateway is lent in {} ({why}), so nothing is read for \
                 cells until one is",
                token.display()
            ),
            Some(_) => {}
        }
        unlent = missing.is_some();
        std::thread::sleep(every);
    }
}

/// Why no token for the gateway is lent in `token`, or none where one
/// is: a file not there yet is a lender that hasn't written one, and a
/// file that can't be read says why.
fn unlent_because(token: &Path) -> Option<String> {
    match std::fs::read_to_string(token) {
        Ok(lent) if lent.trim().is_empty() => Some("the file is empty".to_owned()),
        Ok(_) => None,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            Some("no file is there".to_owned())
        }
        Err(error) => Some(format!("the file can't be read: {error}")),
    }
}
