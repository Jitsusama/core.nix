//! slack-unreads reading Slack for the cells that sense it: what the
//! node's cells want is asked of a stand-in mycelium, read from the
//! stand-in Slack and handed back as a stamp, a count and ids; nothing
//! is asked of Slack for a cell while none wants anything; and no word
//! of a planted message, its author or its channel shows in anything
//! the daemon writes or says to mycelium or its journal.

use std::collections::BTreeSet;
use std::fs::File;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{Running, StandIn, credentials, forget, listed, socket, unreads_command, until};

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
/// channel named for a ledger room, read; and a thread there with four
/// replies.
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
    } else if line.contains("conversations.history?channel=D1") {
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

/// A slack-unreads reading for cells, with what it and its stand-in
/// mycelium keep, all in one folder of the case's own.
struct Sensing {
    program: Running,
    folder: PathBuf,
    credentials: PathBuf,
}

impl Sensing {
    /// Started over `stand_in`, its node's cells wanting `wants`, a
    /// unit a line. Its stand-in mycelium keeps each word it is run
    /// with in `asked` and all it is handed in `found`, and the
    /// daemon's journal is kept in `journal`.
    fn started(test: &str, stand_in: &StandIn, wants: &str) -> Self {
        let folder =
            std::env::temp_dir().join(format!("slack-sense-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("wants"), wants).unwrap();
        let mycelium = folder.join("mycelium");
        std::fs::write(
            &mycelium,
            concat!(
                "#!/bin/sh\n",
                "here=$(dirname \"$0\")\n",
                "printf '%s\\n' \"$@\" '' >> \"$here/asked\"\n",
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
            .env("SLACK_SENSE_WORKSPACE", "harbour")
            .env("SLACK_RECEPTOR_HOSTS", "code.example")
            .env("SLACK_RECEPTOR_OWNERS", "work=acme")
            .env("HOME", &folder)
            .env("XDG_CACHE_HOME", folder.join("cache"))
            .env("XDG_STATE_HOME", folder.join("state"));
        let mut command = unreads_command(command, stand_in, &credentials, &run);
        command.stderr(Stdio::from(File::create(folder.join("journal")).unwrap()));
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
}

impl Drop for Sensing {
    fn drop(&mut self) {
        let _ = self.program.end();
        forget(&self.credentials);
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Every regular file under `folder`, with what it holds as text.
fn files(folder: &Path) -> Vec<(PathBuf, String)> {
    let mut held = Vec::new();
    let mut folders = vec![folder.to_owned()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).unwrap().flatten() {
            let kind = entry.file_type().unwrap();
            if kind.is_dir() {
                folders.push(entry.path());
            } else if kind.is_file() {
                let text =
                    String::from_utf8_lossy(&std::fs::read(entry.path()).unwrap_or_default())
                        .into_owned();
                held.push((entry.path(), text));
            }
        }
    }
    held
}

const WANTS: &str = "slack/harbour/channels/D1\n\
                     slack/harbour/channels/C2/1796490000.000100\n\
                     slack/harbour/mentions/U0\n\
                     slack/harbour/channels/C9\n\
                     slack/quay/channels/C2\n";

#[test]
fn what_cells_sense_of_slack_is_read_and_handed_on_as_a_stamp_a_count_and_ids() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("read", &stand_in, WANTS);
    let line = |unit: &str, fields: serde_json::Value| {
        serde_json::json!({"unit": unit, "fields": fields}).to_string()
    };
    let handed = BTreeSet::from([
        line(
            "slack/harbour/channels/D1",
            serde_json::json!({"latest": "1796497200.000200"}),
        ),
        line(
            "slack/harbour/channels/C2/1796490000.000100",
            serde_json::json!({"latest": "1796497900.000700", "replies": 4}),
        ),
        line(
            "slack/harbour/mentions/U0",
            serde_json::json!({"latest": "1796497200.000200", "where": "D1"}),
        ),
    ]);
    until("what was read was never handed to the node", || {
        sensing.found() == handed
    });
    // A channel Slack won't read with the sign-in, and a unit of another
    // workspace, are handed as nothing; only the first was asked of Slack.
    let heard = stand_in.heard();
    let asked = |what: &str| {
        heard
            .iter()
            .filter(|heard| heard.line.contains(what))
            .count()
    };
    assert!(
        asked("conversations.history?channel=C9&limit=1 ") > 0,
        "a channel of this workspace is asked of Slack, which refuses it: {heard:?}"
    );
    assert_eq!(
        asked("channel=C2&limit=1 "),
        0,
        "a unit of another workspace is asked of nobody"
    );
    until("the round was never said in the journal", || {
        sensing.kept("journal").contains(
            "<5>cells sense 5 units of Slack, 1 of them of no unit read here, read for the \
             node as they change",
        )
    });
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
    assert_eq!(sensing.asked("found"), 0, "and nothing is handed on");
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
        sensing
            .kept("journal")
            .contains("cells sense 5 units of Slack")
    });
    // The daemon held every planted word: the shell, which shows Joel
    // his messages, is served them over its socket and nowhere else.
    until("the planted message was never held", || {
        socket(&sensing.program.run).exists()
            && !listed(&sensing.program.run, "slack-message").is_empty()
    });
    let served = serde_json::Value::from(listed(&sensing.program.run, "slack-message"))
        .to_string()
        .to_lowercase();
    for word in ["marmalade", "quokka", "peregrine"] {
        assert!(served.contains(word), "the plant never reached the daemon");
    }
    let written = files(&sensing.folder);
    assert!(
        written.iter().any(|(file, _)| file.ends_with("found"))
            && written.iter().any(|(file, _)| file.ends_with("asked"))
            && written.iter().any(|(file, _)| file.ends_with("journal")),
        "what mycelium was run with and handed, and the journal, are among what is read"
    );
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
