//! slack-unreads reading Slack for the cells that sense it: what the
//! node's cells want is asked of a stand-in mycelium, read from the
//! stand-in Slack and handed back as stamps, counts and ids; a direct
//! message, one person's or a group's and however its id is lettered,
//! and what waits on somebody else are read for nobody; a sign-in of
//! another workspace than the machine names reads nothing; Slack is
//! asked of six units a round at most and of none once it stops a
//! round, while no cell wants anything or while it refuses the sign-in;
//! of what waits a channel's newest is told and a direct message's
//! never, nor one said before the daemon started;
//! a wait Slack asks for while reading for cells leaves Joel's unreads
//! read; a node that won't answer is said once; the receptor says
//! itself failing whenever nothing a cell wants was read or taken; and
//! no word of a planted message, its author or its channel shows in
//! anything the daemon writes or says to mycelium or its journal. What
//! keeps Slack from being read for cells has its cases in failing.rs.

mod failing;

use std::collections::BTreeSet;
use std::fs::File;
use std::os::unix::fs::{DirBuilderExt, PermissionsExt};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::{
    Heard, Running, StandIn, asked as asked_of_the_socket, credentials, forget, listed, socket,
    unreads_command, until,
};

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

/// When the planted direct message was said: long after any clock a
/// case runs by, so always after the daemon under it started, as only
/// such a message is ever told as the newest waiting. A stamp fixed
/// near the day it was written falls before every daemon's start from
/// that day on, and then nothing of it is told whatever sorts it.
const DIRECT_AT: &str = "4102445000.000200";

/// When the planted mention in a channel was said: after any daemon's
/// start too, and before the direct message, so a direct message told
/// as a channel's is would be the newest and show.
const MENTION_AT: &str = "4102444900.000300";

/// A stamp from before any daemon here started, and after every read
/// mark planted.
const BEFORE: &str = "1796497200.000300";

/// Slack holding the planted message: a direct message from Peregrine
/// Saltmarsh, unread, linking a change under a label of its own; a
/// channel named for a ledger room, read, with a thread of four
/// replies, whose history Slack fails to give; a channel, `C4`, with
/// one message unread that mentions the person signed in, said
/// `mention_at`; a group's direct message it lists, `G1`, and one it
/// doesn't, `C7`, lettered as a channel is; two channels it lists
/// nowhere, `C3`, whose newest message says the same words, and `C9`,
/// whose history it refuses; and a conversation it lists nowhere and
/// says the sort of nowhere, `C6`. Every conversation's history says
/// the planted words, a direct message's too, so one read for a cell
/// would show.
fn plant(line: &str, mention_at: &str) -> String {
    let message = concat!(
        r#"{"ts": "DIRECT_AT", "user": "U7", "text": "marmalade quokka "#,
        r#"<https://code.example/acme/world/pull/7|zeppelin thistle>"}"#
    )
    .replace("DIRECT_AT", DIRECT_AT);
    if line.contains("client.counts") {
        concat!(
            r#"{"ok": true, "ims": [{"id": "D1", "has_unreads": true, "mention_count": 1,"#,
            r#""latest": "DIRECT_AT", "last_read": "1796400000.000100"}],"#,
            r#""mpims": [{"id": "G1", "has_unreads": false, "mention_count": 0,"#,
            r#""last_read": "1796400000.000100"}],"#,
            r#""channels": [{"id": "C2", "has_unreads": false,"#,
            r#""mention_count": 0, "last_read": "1796490000.000100"},"#,
            r#"{"id": "C4", "has_unreads": true, "mention_count": 1,"#,
            r#""latest": "MENTION_AT", "last_read": "1796400000.000100"}],"#,
            r#""threads": {"has_unreads": false, "mention_count": 0}}"#
        )
        .replace("DIRECT_AT", DIRECT_AT)
        .replace("MENTION_AT", mention_at)
    } else if line.contains("conversations.info?channel=C4") {
        r#"{"ok": true, "channel": {"id": "C4", "is_channel": true, "name": "thistle"}}"#.into()
    } else if line.contains("conversations.history?channel=C4") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "MENTION_AT", "user": "U7","#,
            r#""text": "<@U0> quokka lantern"}]}"#
        )
        .replace("MENTION_AT", mention_at)
    } else if line.contains("conversations.info?channel=C6") {
        r#"{"ok": true, "channel": {"id": "C6"}}"#.into()
    } else if line.contains("conversations.info?channel=D1") {
        r#"{"ok": true, "channel": {"id": "D1", "is_im": true, "user": "U7"}}"#.into()
    } else if line.contains("conversations.info?channel=C2") {
        r#"{"ok": true, "channel": {"id": "C2", "is_channel": true, "name": "ledger-room"}}"#.into()
    } else if line.contains("conversations.info?channel=G1") {
        concat!(
            r#"{"ok": true, "channel": {"id": "G1", "is_mpim": true, "is_group": true,"#,
            r#""name": "mpdm-peregrine--thistle-1"}}"#
        )
        .into()
    } else if line.contains("conversations.info?channel=C7") {
        concat!(
            r#"{"ok": true, "channel": {"id": "C7", "is_mpim": true, "is_channel": true,"#,
            r#""name": "mpdm-wombat--lantern-1"}}"#
        )
        .into()
    } else if line.contains("conversations.info?channel=C3") {
        r#"{"ok": true, "channel": {"id": "C3", "is_channel": true, "name": "saltmarsh"}}"#.into()
    } else if line.contains("conversations.info?channel=C9") {
        r#"{"ok": true, "channel": {"id": "C9", "is_channel": true, "name": "zeppelin"}}"#.into()
    } else if line.contains("users.info?user=U7") {
        r#"{"ok": true, "user": {"id": "U7", "profile": {"real_name": "Peregrine Saltmarsh"}}}"#
            .into()
    } else if line.contains("conversations.history?channel=C2") {
        "HTTP/1.1 500 Internal Server Error".into()
    } else if ["D1", "C3", "C6", "G1", "C7"]
        .iter()
        .any(|id| line.contains(&format!("conversations.history?channel={id}")))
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

/// The planted Slack, its mention in a channel said after any daemon's
/// start.
fn planted(line: &str) -> String {
    plant(line, MENTION_AT)
}

/// The planted Slack, its mention in a channel said before any daemon
/// here started and still unread.
fn planted_before(line: &str) -> String {
    plant(line, BEFORE)
}

/// The planted Slack, but listing among its groups' direct messages the
/// one lettered as a channel is, `C7`.
fn grouped(line: &str) -> String {
    let said = planted(line);
    if line.contains("client.counts") {
        said.replace(
            r#""mpims": ["#,
            r#""mpims": [{"id": "C7", "has_unreads": false, "mention_count": 0}, "#,
        )
    } else {
        said
    }
}

/// The planted Slack, but listing the group's direct message lettered
/// as a channel is, `C7`, among its channels, with a message waiting
/// on the person in it said after the mention in a channel: what
/// Slack's own word for the conversation says is a group's direct
/// message all the same.
fn misfiled(line: &str) -> String {
    let said = planted(line);
    if line.contains("conversations.history?channel=C7") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "DIRECT_AT", "user": "U7","#,
            r#""text": "<@U0> marmalade lantern"}]}"#
        )
        .replace("DIRECT_AT", DIRECT_AT)
    } else if line.contains("client.counts") {
        said.replace(
            r#""channels": ["#,
            &concat!(
                r#""channels": [{"id": "C7", "has_unreads": true, "mention_count": 1,"#,
                r#""latest": "DIRECT_AT", "last_read": "1796400000.000100"}, "#
            )
            .replace("DIRECT_AT", DIRECT_AT),
        )
    } else {
        said
    }
}

/// Slack with nothing unread, eight channels the person has never read
/// and a message in every channel it is asked the history of.
fn quiet(line: &str) -> String {
    if line.contains("client.counts") {
        let channels: Vec<String> = (1..=8)
            .map(|channel| {
                format!(r#"{{"id": "C{channel}", "has_unreads": false, "mention_count": 0}}"#)
            })
            .collect();
        format!(
            concat!(
                r#"{{"ok": true, "ims": [], "mpims": [], "channels": [{}],"#,
                r#""threads": {{"has_unreads": false, "mention_count": 0}}}}"#
            ),
            channels.join(", ")
        )
    } else if line.contains("conversations.info?channel=C") {
        r#"{"ok": true, "channel": {"is_channel": true, "name": "quiet"}}"#.into()
    } else if line.contains("conversations.history?channel=C") {
        r#"{"ok": true, "messages": [{"ts": "1796497200.000200"}]}"#.into()
    } else {
        r#"{"ok": false, "error": "unknown_method"}"#.into()
    }
}

/// `quiet`, but answering a fault of its own whenever it is asked of
/// the first channel.
fn faulting(line: &str) -> String {
    if line.contains("conversations.history?channel=C1&") {
        r#"{"ok": false, "error": "internal_error"}"#.into()
    } else {
        quiet(line)
    }
}

/// `quiet`, but asking to be left alone for five minutes, as Slack
/// does, whenever it is asked of the first channel.
fn limiting(line: &str) -> String {
    if line.contains("conversations.history?channel=C1&") {
        "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 300".into()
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
    /// The id the machine names the workspace read for cells by, where
    /// it names one.
    team: Option<&'static str>,
    /// The hosts the machine declares changes on, where not the plain
    /// one.
    hosts: Option<&'static str>,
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
                // As mycelium does where it refuses a line of what was
                // found: what it took, counted, which turns each round.
                "  if [ \"$4\" = found ]; then\n",
                "    echo \"moved $(grep -c . \"$here/asked\"), same 0, unwanted 0, refused 1\"\n",
                "  fi\n",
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
        // Never taken from whoever runs the tests, which would read
        // nothing for cells in every case here.
        match odd.team {
            Some(team) => command.env("SLACK_SENSE_TEAM", team),
            None => command.env_remove("SLACK_SENSE_TEAM"),
        };
        if odd.only_senses {
            command
                .env_remove("SLACK_RECEPTOR_HOSTS")
                .env_remove("SLACK_RECEPTOR_OWNERS");
        } else {
            command
                .env("SLACK_RECEPTOR_HOSTS", odd.hosts.unwrap_or("code.example"))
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

/// Every request `heard` holds from before Slack was asked what is
/// unread for the time after its `rounds`th, which opens each of the
/// daemon's rounds: each request's first line, in order of its
/// letters, so two daemons' rounds are compared ask for ask whatever
/// order each asked in. None while fewer rounds were heard whole.
fn asked_in(heard: &[Heard], rounds: usize) -> Option<Vec<String>> {
    let mut opened = 0;
    let mut lines = Vec::new();
    for heard in heard {
        if heard.line.contains("client.counts") {
            opened += 1;
        }
        if opened > rounds {
            lines.sort();
            return Some(lines);
        }
        lines.push(heard.line.clone());
    }
    None
}

/// What cells want of the planted Slack: a channel, a thread and what
/// waits on the person signed in, each read; a channel Slack won't read
/// with the sign-in and a conversation it won't say the sort of; and
/// six units nothing here reads: one person's
/// direct message, a group's that Slack lists, a thread of a group's
/// that it doesn't list and letters as a channel, that one's newest,
/// what waits on somebody else and a unit of another workspace.
const WANTS: &str = "slack/harbour/channels/C3\n\
                     slack/harbour/channels/C2/1796490000.000100\n\
                     slack/harbour/mentions/U0\n\
                     slack/harbour/channels/C9\n\
                     slack/harbour/channels/C6\n\
                     slack/harbour/channels/D1\n\
                     slack/harbour/channels/G1\n\
                     slack/harbour/channels/C7/1796497200.000200\n\
                     slack/harbour/channels/C7\n\
                     slack/harbour/mentions/U7\n\
                     slack/quay/channels/C2\n";

/// What the journal says of a round over `WANTS`.
const ROUND: &str = "<5>cells sense 11 units of Slack: 6 of no unit read here, 2 Slack wouldn't \
                     read with this sign-in, the rest read for the node as they change";

/// What a cell is handed of what waits on the person in the planted
/// Slack: that two messages do, and of the one in a channel when it
/// was said and where. Of the direct message, said after it, nothing:
/// neither when it was said nor which conversation it is in.
fn two_wait() -> String {
    line(
        "slack/harbour/mentions/U0",
        serde_json::json!({"waiting": 2, "latest": MENTION_AT, "where": "C4"}),
    )
}

/// What cells are handed of the planted Slack over `WANTS`: a
/// channel's newest stamp, a thread's with its replies, and what
/// waits.
fn handed() -> BTreeSet<String> {
    BTreeSet::from([
        line(
            "slack/harbour/channels/C3",
            serde_json::json!({"latest": DIRECT_AT}),
        ),
        line(
            "slack/harbour/channels/C2/1796490000.000100",
            serde_json::json!({"latest": "1796497900.000700", "replies": 4}),
        ),
        two_wait(),
    ])
}

/// Whether `heard` holds a read made for a cell of the conversation
/// `id`: its history by one message, or a thread's replies.
fn read_for_a_cell(heard: &[Heard], id: &str) -> bool {
    times(
        heard,
        &format!("conversations.history?channel={id}&limit=1 "),
    ) > 0
        || times(heard, &format!("conversations.replies?channel={id}&")) > 0
}

/// How the receptor was said to stand, each state once.
fn states(sensing: &Sensing) -> BTreeSet<String> {
    let asked = sensing.kept("asked");
    let mut words = asked.lines();
    let mut states = BTreeSet::new();
    while let Some(word) = words.next() {
        if word == "--state" {
            states.extend(words.next().map(str::to_owned));
        }
    }
    states
}

#[test]
fn what_cells_sense_of_slack_is_read_and_handed_on_as_stamps_counts_and_ids() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("read", &stand_in, WANTS);
    let handed = handed();
    until("what was read was never handed to the node", || {
        sensing.found() == handed
    });
    until("the round was never said in the journal", || {
        sensing.journalled(ROUND) > 0
    });
    // Rounds enough for each unit to have had its turn many times.
    let rounds = sensing.asked("wants");
    until("the daemon made no more rounds", || {
        sensing.asked("wants") >= rounds + 8
    });
    // A channel Slack won't read with the sign-in is asked of it; a
    // direct message and a unit of another workspace are asked of
    // nobody, though Slack would answer for either.
    let heard = stand_in.heard();
    assert!(
        times(&heard, "conversations.history?channel=C9&limit=1 ") > 0,
        "a channel of this workspace is asked of Slack, which refuses it: {heard:?}"
    );
    for direct in ["D1", "G1", "C7"] {
        assert!(
            !read_for_a_cell(&heard, direct),
            "{direct} is a direct message by what Slack says, read for no cell: {heard:?}"
        );
    }
    assert!(
        times(&heard, "conversations.info?channel=C6 ") > 0 && !read_for_a_cell(&heard, "C6"),
        "a conversation Slack won't say the sort of is asked what it is and read for no \
         cell: {heard:?}"
    );
    assert_eq!(
        (
            times(&heard, "conversations.info?channel=C7 "),
            times(&heard, "conversations.info?channel=C3 ")
        ),
        (1, 1),
        "a conversation Slack's lists don't hold is asked what it is once, and that is \
         kept: {heard:?}"
    );
    assert_eq!(
        sensing.found(),
        handed,
        "and nothing more was ever handed on, of a direct message least of all"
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
fn a_conversation_slack_lists_as_a_channel_and_says_is_direct_is_read_for_no_cell() {
    let stand_in = StandIn::new(misfiled);
    let sensing = Sensing::started("misfiled", &stand_in, WANTS);
    let three_wait = line(
        "slack/harbour/mentions/U0",
        serde_json::json!({"waiting": 3, "latest": MENTION_AT, "where": "C4"}),
    );
    until(
        "what waits was never told with the channel's message",
        || sensing.found().contains(&three_wait),
    );
    let rounds = sensing.asked("wants");
    until("the daemon made no more rounds", || {
        sensing.asked("wants") >= rounds + 8
    });
    let heard = stand_in.heard();
    assert!(
        !read_for_a_cell(&heard, "C7"),
        "the list Slack files a conversation in is one word, and its history is read \
         for a cell only on two: {heard:?}"
    );
    let found = sensing.found();
    assert!(
        !found
            .iter()
            .any(|line| line.contains("\"C7\"")
                || line.contains(DIRECT_AT) && line.contains("mentions")),
        "nor is a message waiting in it told of by its stamp or its place, though it \
         is the newest: {found:?}"
    );
}

#[test]
fn what_waits_on_the_person_costs_slack_one_ask_of_what_a_conversation_is_once() {
    // Rounds enough that what waits was handed on in many of them.
    const ROUNDS: usize = 12;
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
    let handed = BTreeSet::from([two_wait()]);
    until("what waits was never handed to the node", || {
        sensing.found() == handed
    });
    until("neither daemon made its rounds", || {
        asked_in(&stand_in.heard(), ROUNDS).is_some() && asked_in(&plain.heard(), ROUNDS).is_some()
    });
    assert_eq!(
        unsensing.asked("wants"),
        0,
        "a machine saying no word asks no node what its cells want"
    );
    let mut more = asked_in(&stand_in.heard(), ROUNDS).unwrap_or_default();
    for asked in asked_in(&plain.heard(), ROUNDS).unwrap_or_default() {
        let at = more.iter().position(|line| *line == asked);
        let at =
            at.unwrap_or_else(|| panic!("{asked} was asked by the daemon telling no cell alone"));
        more.remove(at);
    }
    assert_eq!(
        more.len(),
        1,
        "over as many rounds, a daemon telling a cell what waits asks Slack what one \
         telling no cell does and one thing more: {more:?}"
    );
    assert!(
        more[0].contains("conversations.info?channel=C4 "),
        "what sort the conversation of the newest message waiting is, once, before it \
         is told of as a channel's: {more:?}"
    );
    assert_eq!(
        sensing.found(),
        handed,
        "and what waits was told all the while"
    );
}

#[test]
fn a_mention_said_before_the_daemon_started_is_counted_and_never_told_as_the_newest() {
    let stand_in = StandIn::new(planted_before);
    let wants = "slack/harbour/mentions/U0\n";
    let sensing = Sensing::started("before", &stand_in, wants);
    let counted = BTreeSet::from([line(
        "slack/harbour/mentions/U0",
        serde_json::json!({"waiting": 2}),
    )]);
    until("what waits was never handed to the node", || {
        sensing.found() == counted
    });
    let rounds = sensing.asked("found");
    until("the daemon made no more rounds", || {
        sensing.asked("found") >= rounds + 4
    });
    assert_eq!(
        sensing.found(),
        counted,
        "a message that waited before the daemon started is one more waiting, and a \
         daemon started again steps no cell back to it"
    );
}

#[test]
fn a_conversation_slack_wont_say_the_sort_of_is_asked_what_it_is_once() {
    // More rounds than a unit Slack wouldn't read rests.
    const ROUNDS: usize = 30;
    let stand_in = StandIn::new(planted);
    // One Slack says no sort of, one it says it can't find, and a
    // channel read beside them.
    let wants = "slack/harbour/channels/C6\n\
                 slack/harbour/channels/C8\n\
                 slack/harbour/channels/C8/1796490000.000100\n\
                 slack/harbour/channels/C3\n";
    let sensing = Sensing::started("unsaid", &stand_in, wants);
    until("neither was ever asked what it is", || {
        let heard = stand_in.heard();
        times(&heard, "conversations.info?channel=C6 ") > 0
            && times(&heard, "conversations.info?channel=C8 ") > 0
    });
    let rounds = times(&stand_in.heard(), "client.counts");
    until("the daemon made no more rounds", || {
        times(&stand_in.heard(), "client.counts") >= rounds + ROUNDS
    });
    let heard = stand_in.heard();
    assert_eq!(
        (
            times(&heard, "conversations.info?channel=C6 "),
            times(&heard, "conversations.info?channel=C8 ")
        ),
        (1, 1),
        "an id a cell chose that Slack won't sort costs the person's sign-in one ask, \
         whatever rests end meanwhile and however many units name it: {heard:?}"
    );
    assert!(
        !read_for_a_cell(&heard, "C6") && !read_for_a_cell(&heard, "C8"),
        "and nothing of either is read for a cell: {heard:?}"
    );
    assert_eq!(
        sensing.journalled("3 Slack wouldn't read with this sign-in"),
        1,
        "each unit of them is counted as one Slack wouldn't read: {}",
        sensing.kept("journal")
    );
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["reading".to_owned()]),
        "while the channel beside them is read, the receptor says it reads"
    );
}

#[test]
fn a_groups_direct_message_slack_lists_is_read_for_no_cell_however_it_is_lettered() {
    let stand_in = StandIn::new(grouped);
    let sensing = Sensing::started("grouped", &stand_in, WANTS);
    let handed = handed();
    until("what was read was never handed to the node", || {
        sensing.found() == handed
    });
    let rounds = sensing.asked("wants");
    until("the daemon made no more rounds", || {
        sensing.asked("wants") >= rounds + 8
    });
    let heard = stand_in.heard();
    assert!(
        !read_for_a_cell(&heard, "C7"),
        "a group's direct message is one by the list Slack gives it in, though it is \
         lettered as a channel is: {heard:?}"
    );
    assert_eq!(sensing.found(), handed, "and nothing of it was handed on");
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
    for channel in 1..=8 {
        let asked = |what: &str| {
            heard
                .iter()
                .position(|heard| heard.line.contains(&format!("{what}?channel=C{channel}")))
        };
        assert_eq!(
            times(&heard, &format!("conversations.info?channel=C{channel} ")),
            1,
            "C{channel} is asked what it is once, though Slack lists it as a channel: \
             {heard:?}"
        );
        assert!(
            asked("conversations.info") < asked("conversations.history"),
            "and before anything of it is read for a cell: {heard:?}"
        );
    }
    until("the receptor was never said", || sensing.asked("say") >= 3);
    assert_eq!(
        states(&sensing),
        BTreeSet::from(["reading".to_owned()]),
        "a daemon reading cells' units says it reads, though nothing waits on the person"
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
    assert_eq!(
        sensing.journalled("Slack's receptor names no change"),
        0,
        "a machine that declared no host meant none, so nothing is said of it: {}",
        sensing.kept("journal")
    );
}

#[test]
fn a_host_declared_and_unusable_is_said_where_the_daemon_says_its_counts_all_the_same() {
    let stand_in = StandIn::new(planted);
    let odd = Odd {
        hosts: Some("forge"),
        ..Odd::default()
    };
    let sensing = Sensing::odd("amiss", &stand_in, WANTS, odd);
    until("the receptor was never said", || sensing.asked("say") >= 3);
    assert_eq!(
        sensing.journalled("<4>Slack's receptor names no change: the machine declares a host"),
        1,
        "why no review request feeds a cell is said at the start: {}",
        sensing.kept("journal")
    );
    let asked = sensing.kept("asked");
    assert!(
        asked.contains("--state\nreading\n") && !asked.contains("--item"),
        "the counts are said, and no change is named: {asked}"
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
    // A notice asked of by the planted channel's name, whose history
    // Slack fails to give: the daemon says so in its journal, by the
    // channel's id and never by the name it was asked with.
    until("the planted channel was never named", || {
        let posted = asked_of_the_socket(
            &sensing.program.run,
            &serde_json::json!({"id": 1, "ask": "posted", "channel": "#ledger-room",
                "words": "wombat lantern", "at": 1_796_490_000_000_u64}),
        );
        posted["error"]["code"] == "refused"
    });
    until(
        "the history Slack failed to give was never journalled",
        || sensing.journalled("<4>couldn't read the history of the channel C2") > 0,
    );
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
