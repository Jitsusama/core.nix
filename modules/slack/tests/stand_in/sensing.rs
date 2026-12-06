//! slack-unreads reading Slack for the cells that sense it: what the
//! node's cells want is asked of a stand-in mycelium, read from the
//! stand-in Slack and handed back as stamps, counts and ids; a direct
//! message and what waits on somebody else are read for nobody; Slack
//! is asked of six units a round at most and of none once it stops a
//! round, while no cell wants anything or while it refuses the sign-in;
//! a node that won't answer is said once; a daemon that only senses
//! still says Slack's receptor; and no word of a planted message, its
//! author or its channel shows in anything the daemon writes or says to
//! mycelium or its journal.

use std::collections::BTreeSet;
use std::fs::File;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{Heard, Running, StandIn, credentials, forget, listed, socket, unreads_command, until};

/// The words planted in Slack: a message's, its link's label, a
/// thread's, a person's name and a channel's. None is a word of the
/// daemon's own, of a unit or of the stand-ins' paths.
const PLANTED: [&str; 9] = [
    "marmalade",
    "quokka",
    "zeppelin",
    "thistle",
    "wombat",
    "lantern",
    "peregrine",
    "saltmarsh",
    "ledger",
];

/// Slack holding the planted message: a direct message from Peregrine
/// Saltmarsh, unread, linking a change under a label of its own; a
/// channel named for a ledger room, read, with a thread of four
/// replies; and a channel the person reads nothing of, whose newest
/// message says the same words.
fn planted(line: &str) -> String {
    let message = concat!(
        r#"{"ts": "1796497200.000200", "user": "U7", "text": "marmalade quokka "#,
        r#"<https://code.example/acme/world/pull/7|zeppelin thistle>"}"#
    );
    if line.contains("client.counts") {
        concat!(
            r#"{"ok": true, "ims": [{"id": "D1", "has_unreads": true, "mention_count": 1,"#,
            r#""latest": "1796497200.000200", "last_read": "1796400000.000100"}],"#,
            r#""mpims": [], "channels": [{"id": "C2", "has_unreads": false,"#,
            r#""mention_count": 0, "last_read": "1796490000.000100"}],"#,
            r#""threads": {"has_unreads": false, "mention_count": 0}}"#
        )
        .into()
    } else if line.contains("conversations.info?channel=D1") {
        r#"{"ok": true, "channel": {"id": "D1", "is_im": true, "user": "U7"}}"#.into()
    } else if line.contains("conversations.info?channel=C2") {
        r#"{"ok": true, "channel": {"id": "C2", "is_channel": true, "name": "ledger-room"}}"#.into()
    } else if line.contains("users.info?user=U7") {
        r#"{"ok": true, "user": {"id": "U7", "profile": {"real_name": "Peregrine Saltmarsh"}}}"#
            .into()
    } else if line.contains("conversations.history?channel=D1")
        || line.contains("conversations.history?channel=C3")
    {
        format!(r#"{{"ok": true, "messages": [{message}]}}"#)
    } else if line.contains("conversations.replies?channel=C2") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "1796490000.000100", "user": "U7","#,
            r#""text": "wombat lantern", "reply_count": 4,"#,
            r#""latest_reply": "1796497900.000700", "reply_users": ["U7"]}]}"#
        )
        .into()
    } else if line.contains("conversations.history?channel=C9") {
        r#"{"ok": false, "error": "channel_not_found"}"#.into()
    } else {
        r#"{"ok": false, "error": "unknown_method"}"#.into()
    }
}

/// Slack with nothing unread and a message in every channel it is asked
/// the history of.
fn quiet(line: &str) -> String {
    if line.contains("client.counts") {
        concat!(
            r#"{"ok": true, "ims": [], "mpims": [], "channels": [],"#,
            r#""threads": {"has_unreads": false, "mention_count": 0}}"#
        )
        .into()
    } else if line.contains("conversations.history?channel=C") {
        r#"{"ok": true, "messages": [{"ts": "1796497200.000200"}]}"#.into()
    } else {
        r#"{"ok": false, "error": "unknown_method"}"#.into()
    }
}

/// `quiet`, but asking to be left alone whenever it is asked of the
/// first channel.
fn limiting(line: &str) -> String {
    if line.contains("conversations.history?channel=C1&") {
        r#"{"ok": false, "error": "ratelimited"}"#.into()
    } else {
        quiet(line)
    }
}

/// How a case's stand-ins differ from the plain ones.
#[derive(Clone, Copy, Default)]
struct Odd {
    /// The act the stand-in mycelium fails at, saying no node answers.
    fails: Option<&'static str>,
    /// Whether the machine declares no host whose changes the receptor
    /// names, so the daemon only senses.
    only_senses: bool,
    /// Whether the machine says no workspace's word, so the daemon
    /// reads nothing for cells.
    senses_nothing: bool,
}

/// A slack-unreads reading for cells, with what it and its stand-in
/// mycelium keep, all in one folder of the case's own.
struct Sensing {
    program: Running,
    folder: PathBuf,
    credentials: PathBuf,
}

impl Sensing {
    /// Started over `stand_in`, its node's cells wanting `wants`, a
    /// unit a line, with stand-ins as plain as they come.
    fn started(test: &str, stand_in: &StandIn, wants: &str) -> Self {
        Self::odd(test, stand_in, wants, Odd::default())
    }

    /// Started over `stand_in`, its node's cells wanting `wants`, a
    /// unit a line. Its stand-in mycelium keeps each word it is run
    /// with in `asked` and all it is handed in `found`, and everything
    /// the daemon prints, its journal, is kept in `journal`. The folder
    /// is made afresh, open to this user alone, so nothing another run
    /// or user left is read as this one's.
    fn odd(test: &str, stand_in: &StandIn, wants: &str, odd: Odd) -> Self {
        let folder =
            std::env::temp_dir().join(format!("slack-sense-{test}-{}", std::process::id()));
        if let Err(error) = std::fs::DirBuilder::new().mode(0o700).create(&folder) {
            panic!(
                "{} couldn't be made afresh, so the case might read what another left \
                 in it: {error}",
                folder.display()
            );
        }
        std::fs::write(folder.join("wants"), wants).unwrap();
        if let Some(act) = odd.fails {
            std::fs::write(folder.join(format!("fails-{act}")), "").unwrap();
        }
        let mycelium = folder.join("mycelium");
        std::fs::write(
            &mycelium,
            concat!(
                "#!/bin/sh\n",
                "here=$(dirname \"$0\")\n",
                "printf '%s\\n' \"$@\" '' >> \"$here/asked\"\n",
                "if [ -e \"$here/fails-$4\" ]; then\n",
                "  cat > /dev/null\n",
                "  echo 'no node answers' >&2\n",
                "  exit 1\n",
                "fi\n",
                "case \"$4\" in\n",
                "  wants) cat \"$here/wants\" ;;\n",
                "  found) cat >> \"$here/found\" ;;\n",
                "esac\n",
            ),
        )
        .unwrap();
        std::fs::set_permissions(&mycelium, std::fs::Permissions::from_mode(0o700)).unwrap();
        let credentials = credentials(&format!("sense-{test}"));
        let run = folder.join("run");
        let mut command = Command::new(env!("CARGO_BIN_EXE_slack-unreads"));
        command
            .env("MYCELIUM", &mycelium)
            .env("MYCELIUM_REALM", "work")
            .env("HOME", &folder)
            .env("XDG_CACHE_HOME", folder.join("cache"))
            .env("XDG_STATE_HOME", folder.join("state"));
        if odd.senses_nothing {
            command.env_remove("SLACK_SENSE_WORKSPACE");
        } else {
            command.env("SLACK_SENSE_WORKSPACE", "harbour");
        }
        if odd.only_senses {
            command
                .env_remove("SLACK_RECEPTOR_HOSTS")
                .env_remove("SLACK_RECEPTOR_OWNERS");
        } else {
            command
                .env("SLACK_RECEPTOR_HOSTS", "code.example")
                .env("SLACK_RECEPTOR_OWNERS", "work=acme");
        }
        let mut command = unreads_command(command, stand_in, &credentials, &run);
        let journal = File::create(folder.join("journal")).unwrap();
        command
            .stdout(Stdio::from(journal.try_clone().unwrap()))
            .stderr(Stdio::from(journal));
        Self {
            program: Running {
                child: command.spawn().unwrap(),
                run,
            },
            folder,
            credentials,
        }
    }

    /// What a file of the folder holds, empty while it isn't there.
    fn kept(&self, name: &str) -> String {
        std::fs::read_to_string(self.folder.join(name)).unwrap_or_default()
    }

    /// Each line handed to mycelium so far, once, as JSON.
    fn found(&self) -> BTreeSet<String> {
        self.kept("found")
            .lines()
            .map(|line| {
                let said: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
                said.to_string()
            })
            .collect()
    }

    /// How often mycelium was run to do `act` over Slack.
    fn asked(&self, act: &str) -> usize {
        let words = format!("--realm\nwork\nreceptors\n{act}\nslack\n");
        self.kept("asked").matches(&words).count()
    }

    /// How often the journal says `words`.
    fn journalled(&self, words: &str) -> usize {
        self.kept("journal").matches(words).count()
    }
}

impl Drop for Sensing {
    fn drop(&mut self) {
        let _ = self.program.end();
        forget(&self.credentials);
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Every regular file under `folder`, with what it holds as text. One
/// that can't be read fails the case: it might hold what is looked for.
fn files(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut held = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        let entries = std::fs::read_dir(&folder)
            .unwrap_or_else(|error| panic!("{} couldn't be listed: {error}", folder.display()));
        for entry in entries {
            let entry = entry
                .unwrap_or_else(|error| panic!("{} couldn't be listed: {error}", folder.display()));
            let (path, kind) = (entry.path(), entry.file_type().unwrap());
            if kind.is_dir() {
                folders.push(path);
            } else if kind.is_file() {
                let bytes = std::fs::read(&path)
                    .unwrap_or_else(|error| panic!("{} couldn't be read: {error}", path.display()));
                held.push((path, String::from_utf8_lossy(&bytes).into_owned()));
            }
        }
    }
    held
}

/// A line as mycelium is handed one: a unit and what it holds.
fn line(unit: &str, fields: serde_json::Value) -> String {
    let mut line = serde_json::Map::new();
    line.insert("fields".to_owned(), fields);
    line.insert("unit".to_owned(), unit.into());
    serde_json::Value::Object(line).to_string()
}

/// How often `heard` holds a request whose first line holds `what`.
fn times(heard: &[Heard], what: &str) -> usize {
    heard
        .iter()
        .filter(|heard| heard.line.contains(what))
        .count()
}

/// The methods of Slack `heard` holds, each once: what a request asks
/// for, before what it asks it of.
fn methods(heard: &[Heard]) -> BTreeSet<String> {
    heard
        .iter()
        .filter_map(|heard| heard.line.split(['?', ' ']).nth(1))
        .map(str::to_owned)
        .collect()
}

/// What cells want of the planted Slack: a channel, a thread and what
/// waits on the person signed in, each read; a channel Slack won't read
/// with the sign-in; and three units nothing here reads, a direct
/// message, what waits on somebody else and a unit of another
/// workspace.
const WANTS: &str = "slack/harbour/channels/C3\n\
                     slack/harbour/channels/C2/1796490000.000100\n\
                     slack/harbour/mentions/U0\n\
                     slack/harbour/channels/C9\n\
                     slack/harbour/channels/D1\n\
                     slack/harbour/mentions/U7\n\
                     slack/quay/channels/C2\n";

/// What the journal says of a round over `WANTS`.
const ROUND: &str = "<5>cells sense 7 units of Slack: 3 of no unit read here, 1 Slack wouldn't \
                     read with this sign-in, the rest read for the node as they change";

#[test]
fn what_cells_sense_of_slack_is_read_and_handed_on_as_stamps_counts_and_ids() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("read", &stand_in, WANTS);
    let handed = BTreeSet::from([
        line(
            "slack/harbour/channels/C3",
            serde_json::json!({"latest": "1796497200.000200"}),
        ),
        line(
            "slack/harbour/channels/C2/1796490000.000100",
            serde_json::json!({"latest": "1796497900.000700", "replies": 4}),
        ),
        line(
            "slack/harbour/mentions/U0",
            serde_json::json!({"waiting": 1, "latest": "1796497200.000200", "where": "D1"}),
        ),
    ]);
    until("what was read was never handed to the node", || {
        sensing.found() == handed
    });
    until("the round was never said in the journal", || {
        sensing.journalled(ROUND) > 0
    });
    // A channel Slack won't read with the sign-in is asked of it; a
    // direct message and a unit of another workspace are asked of
    // nobody, though Slack would answer for either.
    let heard = stand_in.heard();
    assert!(
        times(&heard, "conversations.history?channel=C9&limit=1 ") > 0,
        "a channel of this workspace is asked of Slack, which refuses it: {heard:?}"
    );
    assert_eq!(
        times(&heard, "channel=D1&limit=1 "),
        0,
        "a direct message is read for no cell: {heard:?}"
    );
    assert_eq!(
        times(&heard, "channel=C2&limit=1 "),
        0,
        "a unit of another workspace is asked of nobody: {heard:?}"
    );
    assert_eq!(
        sensing.journalled("<5>cells sense"),
        1,
        "a round that goes as the last did is said once: {}",
        sensing.kept("journal")
    );
}

#[test]
fn slack_is_asked_nothing_for_a_cell_while_no_cell_wants_anything() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("none", &stand_in, "");
    until("the node was never asked what its cells want", || {
        sensing.asked("wants") >= 4
    });
    let heard = stand_in.heard();
    assert!(
        !heard
            .iter()
            .any(|heard| heard.line.contains("limit=1 ") || heard.line.contains("replies")),
        "nothing wanted, nothing is read for a cell: {heard:?}"
    );
    assert_eq!(
        sensing.asked("found"),
        0,
        "nothing read, nothing is handed on"
    );
}

#[test]
fn what_waits_on_the_person_costs_slack_no_read_of_its_own() {
    let stand_in = StandIn::new(planted);
    let wants = "slack/harbour/mentions/U0\nslack/quay/channels/C2\n";
    let sensing = Sensing::started("waits", &stand_in, wants);
    // The same Slack as a daemon that reads nothing for cells asks it.
    let plain = StandIn::new(planted);
    let odd = Odd {
        senses_nothing: true,
        ..Odd::default()
    };
    let unsensing = Sensing::odd("plain", &plain, "", odd);
    let handed = BTreeSet::from([line(
        "slack/harbour/mentions/U0",
        serde_json::json!({"waiting": 1, "latest": "1796497200.000200", "where": "D1"}),
    )]);
    until("what waits was never handed to the node", || {
        sensing.found() == handed
    });
    until("neither daemon made its rounds", || {
        sensing.asked("wants") >= 4 && times(&plain.heard(), "client.counts") >= 4
    });
    assert_eq!(
        unsensing.asked("wants"),
        0,
        "a machine saying no word asks no node what its cells want"
    );
    until(
        "reading what waits for a cell asked Slack for what the daemon doesn't ask for \
         the person",
        || methods(&stand_in.heard()) == methods(&plain.heard()),
    );
    let heard = stand_in.heard();
    assert!(
        !heard
            .iter()
            .any(|heard| heard.line.contains("limit=1 ") || heard.line.contains("replies")),
        "what waits is counted from what the daemon reads for the person: {heard:?}"
    );
}

#[test]
fn slack_is_asked_of_six_units_a_round_and_each_gets_its_turn() {
    let stand_in = StandIn::new(quiet);
    let units: Vec<String> = (1..=8)
        .map(|channel| format!("slack/harbour/channels/C{channel}"))
        .collect();
    let wants = units.join("\n") + "\n";
    let sensing = Sensing::started("turns", &stand_in, &wants);
    until("not every unit was read and handed to the node", || {
        sensing.found().len() == 8
    });
    // The daemon opens each of its rounds by asking Slack what is
    // unread, so what it asks for cells between two of those is a round's.
    let heard = stand_in.heard();
    let mut rounds = vec![0];
    for heard in &heard {
        if heard.line.contains("client.counts") {
            rounds.push(0);
        } else if heard.line.contains("limit=1 ") {
            *rounds.last_mut().unwrap() += 1;
        }
    }
    let most = rounds.iter().copied().max().unwrap_or(0);
    assert_eq!(
        most, 6,
        "eight units wanted, six are asked of Slack in a round: {rounds:?}"
    );
    for channel in 1..=8 {
        assert!(
            times(&heard, &format!("channel=C{channel}&limit=1 ")) > 0,
            "C{channel} never had its turn: {heard:?}"
        );
    }
}

#[test]
fn once_slack_stops_a_round_what_was_read_is_handed_on_and_it_is_left_alone() {
    let stand_in = StandIn::new(limiting);
    let wants = "slack/harbour/channels/C1\n\
                 slack/harbour/channels/C2\n\
                 slack/harbour/channels/C3\n\
                 slack/harbour/mentions/U0\n";
    let sensing = Sensing::started("stops", &stand_in, wants);
    // Long enough for the rest after a stop to end and Slack to stop
    // the next round too.
    until("Slack was never asked again after its rest", || {
        times(&stand_in.heard(), "channel=C1&limit=1 ") >= 2
    });
    let heard = stand_in.heard();
    let (asked, rounds) = (times(&heard, "limit=1 "), times(&heard, "client.counts"));
    assert_eq!(
        (
            times(&heard, "channel=C2&limit=1 "),
            times(&heard, "channel=C3&limit=1 ")
        ),
        (0, 0),
        "a round Slack stopped asks it nothing more: {heard:?}"
    );
    assert!(
        rounds >= asked + 10,
        "after a stop Slack is asked nothing for cells for ten rounds: {asked} asked \
         in {rounds} rounds"
    );
    assert_eq!(
        sensing.found(),
        BTreeSet::from([line(
            "slack/harbour/mentions/U0",
            serde_json::json!({"waiting": 0})
        )]),
        "what the round held before the stop is still handed to the node"
    );
    assert_eq!(
        sensing.journalled("<4>Slack stopped a round of reading for cells"),
        1,
        "a stop is said once until Slack answers: {}",
        sensing.kept("journal")
    );
}

#[test]
fn while_slack_refuses_the_sign_in_the_node_is_asked_nothing() {
    let stand_in = StandIn::new(|_| r#"{"ok": false, "error": "invalid_auth"}"#.into());
    let sensing = Sensing::started("refused", &stand_in, WANTS);
    until("the receptor was never said while signed out", || {
        sensing.asked("say") >= 3
    });
    assert_eq!(
        (sensing.asked("wants"), sensing.asked("found")),
        (0, 0),
        "with no sign-in Slack takes, nothing can be read, so nothing is asked"
    );
    let heard = stand_in.heard();
    assert!(
        !heard
            .iter()
            .any(|heard| heard.line.contains("limit=1 ") || heard.line.contains("replies")),
        "nor is Slack asked anything for a cell: {heard:?}"
    );
}

#[test]
fn a_node_that_wont_say_what_is_wanted_is_said_once_and_slack_is_left_alone() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        fails: Some("wants"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("unasked", &stand_in, WANTS, odd);
    until("the node was never asked what its cells want", || {
        sensing.asked("wants") >= 5
    });
    assert_eq!(
        sensing.journalled(
            "<4>the node didn't say what its cells sense of Slack: it ended 1: no node answers"
        ),
        1,
        "the node's own reason is said, once: {}",
        sensing.kept("journal")
    );
    let heard = stand_in.heard();
    assert_eq!(
        (times(&heard, "limit=1 "), sensing.asked("found")),
        (0, 0),
        "what nobody is known to want is neither read nor handed on: {heard:?}"
    );
}

#[test]
fn a_node_that_wont_take_what_was_found_is_said_once() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        fails: Some("found"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("untaken", &stand_in, WANTS, odd);
    until("the node was never handed what was found", || {
        sensing.asked("found") >= 5
    });
    assert_eq!(
        sensing.journalled(
            "<4>the node didn't take what its cells sense of Slack: it ended 1: no node answers"
        ),
        1,
        "the node's own reason is said, once: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        sensing.journalled("<5>cells sense"),
        0,
        "a round the node didn't take isn't said to have gone well: {}",
        sensing.kept("journal")
    );
}

#[test]
fn a_daemon_that_only_senses_still_says_slacks_receptor_naming_no_change() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        only_senses: true,
        ..Odd::default()
    };
    let sensing = Sensing::odd("only", &stand_in, WANTS, odd);
    until("the receptor was never said", || sensing.asked("say") >= 3);
    until("what was read was never handed to the node", || {
        sensing.found().len() == 3
    });
    let asked = sensing.kept("asked");
    assert!(
        asked.contains("--state\nreading\n"),
        "the receptor says it reads, so a reader that stops shows: {asked}"
    );
    assert!(
        !asked.contains("acme") && !asked.contains("code.example"),
        "with no host declared, no change is named: {asked}"
    );
}

#[test]
fn no_word_of_a_message_shows_in_anything_the_daemon_writes_or_says() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("plant", &stand_in, WANTS);
    until("what was read was never handed to the node", || {
        sensing.found().len() == 3
    });
    // The receptor was said beside it, naming the change the message
    // links to, and the journal says how the round went.
    until("the receptor never named the change", || {
        sensing.kept("asked").contains("acme/world#7")
    });
    until("the round was never said in the journal", || {
        sensing.journalled(ROUND) > 0
    });
    // The daemon held every planted word: the shell, which shows Joel
    // his messages, is served them over its socket and nowhere else.
    until("the planted message was never held", || {
        socket(&sensing.program.run).exists()
            && !listed(&sensing.program.run, "slack-message").is_empty()
    });
    until("the planted channel's name was never read", || {
        times(&stand_in.heard(), "conversations.info?channel=C2") > 0
    });
    let served = serde_json::Value::from(listed(&sensing.program.run, "slack-message"))
        .to_string()
        .to_lowercase();
    for word in ["marmalade", "quokka", "peregrine"] {
        assert!(
            served.contains(word),
            "{word:?} of the plant never reached the daemon: {served}"
        );
    }
    let written = files(&sensing.folder);
    for name in ["found", "asked", "journal"] {
        assert!(
            written
                .iter()
                .any(|(file, text)| file.ends_with(name) && !text.is_empty()),
            "{name}, of what mycelium was run with and handed and what the daemon \
             printed, is among what is read, and holds something"
        );
    }
    for (file, text) in &written {
        let text = text.to_lowercase();
        for word in PLANTED {
            assert!(
                !text.contains(word),
                "{} holds {word:?}, a word planted in Slack",
                file.display()
            );
        }
    }
}
