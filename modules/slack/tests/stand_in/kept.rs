//! slack-unreads through a restart: a message Joel read in Slack is still
//! said done by the daemon started after it, as it was, from the file
//! its service names, and by one given no file isn't; and a bot it
//! learned among his direct messages is known the same way.

use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use super::{StandIn, asked, credentials, forget, listed, socket, unreads, unreads_from, until};

/// Whether Joel has read Ada's direct message in Slack, for `read_once`.
static ADA_READ: AtomicBool = AtomicBool::new(false);

/// Slack with one message from Ada in her direct message, unread until
/// `ADA_READ`, and read in Slack from then on.
fn read_once(line: &str) -> String {
    let said = if line.contains("client.counts") {
        let (unread, count, read) = if ADA_READ.load(Ordering::SeqCst) {
            (false, 0, "1730100001.000100")
        } else {
            (true, 1, "1730100000.000100")
        };
        return format!(
            concat!(
                r#"{{"ok": true, "ims": [{{"id": "D1", "has_unreads": {}, "mention_count": {},"#,
                r#""latest": "1730100001.000100", "last_read": "{}"}}], "mpims": [],"#,
                r#""channels": []}}"#
            ),
            unread, count, read
        );
    } else if line.contains("conversations.history?channel=D1") {
        concat!(
            r#"{"ok": true, "messages": ["#,
            r#"{"ts": "1730100001.000100", "user": "U7", "text": "are you there?"}]}"#
        )
    } else if line.contains("conversations.info?channel=D1") {
        r#"{"ok": true, "channel": {"id": "D1", "is_im": true, "user": "U7"}}"#
    } else if line.contains("users.info?user=U7") {
        r#"{"ok": true, "user": {"id": "U7", "profile": {"real_name": "Ada Lovelace"}}}"#
    } else {
        r#"{"ok": false, "error": "unknown_method"}"#
    };
    said.into()
}

#[test]
fn a_message_read_in_slack_is_still_said_done_by_the_daemon_started_after_it() {
    let stand_in = StandIn::new(read_once);
    let path = credentials("unreads-kept");
    let run = path.with_extension("kept");
    let folder = path.with_extension("done");
    // Afresh, so a file an earlier run left stands in for none of this.
    let _ = std::fs::remove_dir_all(&folder);
    let done = folder.join("kept").join("done.json");
    let started = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_slack-unreads"));
        command.env("SLACK_DONE", &done);
        unreads_from(command, &stand_in, &path, &run)
    };
    let mut program = started();
    until("the socket never came", || socket(&run).exists());
    until("Ada's message was never held", || {
        listed(&run, "slack-message").len() == 1
    });
    // Joel reads it in Slack, and it's said done.
    ADA_READ.store(true, Ordering::SeqCst);
    until("Ada's message was never said done", || {
        listed(&run, "slack-message")[0].get("done").is_some()
    });
    let was = listed(&run, "slack-message");
    assert_eq!(
        (&was[0]["done"]["how"], &was[0]["text"]),
        (
            &serde_json::json!("readInSlack"),
            &serde_json::json!("are you there?")
        )
    );
    until("what's done was never kept", || done.exists());
    let mode = std::fs::metadata(&done).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "the file is his alone to read");
    program.stop();
    drop(program);
    // Started again, as a switch does, with Slack saying nothing of it
    // any more: it's said done as it was, when it was.
    let mut again = started();
    until("the socket never came back", || socket(&run).exists());
    until("what was done was never said again", || {
        !listed(&run, "slack-message").is_empty()
    });
    assert_eq!(listed(&run, "slack-message"), was);
    again.stop();
    drop(again);
    // One given nowhere to keep them says none, as each was before.
    let mut bare = unreads(&stand_in, &path, &run);
    until("the socket never came a third time", || {
        socket(&run).exists()
    });
    until("Slack was never heard a third time", || {
        !listed(&run, "slack-account").is_empty()
    });
    assert_eq!(
        listed(&run, "slack-message"),
        Vec::<serde_json::Value>::new()
    );
    bare.stop();
    // Its history was asked for once, by the first, while it was unread.
    let histories = stand_in
        .heard()
        .iter()
        .filter(|heard| heard.line.contains("conversations.history"))
        .count();
    assert_eq!(histories, 1);
    let _ = std::fs::remove_dir_all(folder);
    forget(&path);
}

/// Whether Slack still names the bot's direct message, for `with_a_bot`.
static BOT_NAMED: AtomicU8 = AtomicU8::new(NAMED);

/// What Slack says of the bot's direct message, for `BOT_NAMED`: its
/// name, a fault of its own that may pass, or that there's none such,
/// which asking again won't change.
const NAMED: u8 = 0;
const FAULTED: u8 = 1;
const GONE: u8 = 2;

/// Slack with two direct messages he's read, Ada's and a bot's, the
/// bot's named only while `BOT_NAMED` says so, and what he set, which names him
/// and no channel.
fn with_a_bot(line: &str) -> String {
    let said = if line.contains("client.counts") {
        concat!(
            r#"{"ok": true, "ims": [{"id": "D1", "has_unreads": false, "mention_count": 0,"#,
            r#""last_read": "1730100000.000100"}, {"id": "D5", "has_unreads": false,"#,
            r#""mention_count": 0, "last_read": "1730000000.000100"}], "mpims": [],"#,
            r#""channels": []}"#
        )
    } else if line.contains("conversations.info?channel=D1") {
        r#"{"ok": true, "channel": {"id": "D1", "is_im": true, "user": "U7"}}"#
    } else if line.contains("users.info?user=U7") {
        r#"{"ok": true, "user": {"id": "U7", "profile": {"real_name": "Ada Lovelace"}}}"#
    } else if line.contains("conversations.info?channel=D5") {
        match BOT_NAMED.load(Ordering::SeqCst) {
            NAMED => r#"{"ok": true, "channel": {"id": "D5", "is_im": true, "user": "U8"}}"#,
            FAULTED => r#"{"ok": false, "error": "internal_error"}"#,
            _ => r#"{"ok": false, "error": "channel_not_found"}"#,
        }
    } else if line.contains("users.info?user=U8") {
        concat!(
            r#"{"ok": true, "user": {"id": "U8", "is_bot": true, "real_name": "Deploys","#,
            r#""profile": {"real_name": "Deploys", "display_name": ""}}}"#
        )
    } else if line.contains("users.prefs.get") {
        concat!(
            r#"{"ok": true, "prefs": {"all_notifications_prefs":"#,
            r#""{\"global\": {\"global_desktop\": \"mentions_dms\"}, \"channels\": {}}"}}"#
        )
    } else if line.contains("users.info?user=U0") {
        r#"{"ok": true, "user": {"id": "U0", "name": "joel", "profile": {}}}"#
    } else {
        r#"{"ok": false, "error": "unknown_method"}"#
    };
    said.into()
}

#[test]
fn a_bot_learned_is_still_known_by_the_daemon_started_after_it() {
    let stand_in = StandIn::new(with_a_bot);
    let path = credentials("unreads-bots");
    let run = path.with_extension("bots");
    let folder = path.with_extension("known");
    // Afresh, so a file an earlier run left stands in for none of this.
    let _ = std::fs::remove_dir_all(&folder);
    let known = folder.join("kept").join("bots.json");
    let started = || {
        let mut command = Command::new(env!("CARGO_BIN_EXE_slack-unreads"));
        command.env("SLACK_BOTS", &known);
        unreads_from(command, &stand_in, &path, &run)
    };
    let set = || asked(&run, &serde_json::json!({"id": 1, "ask": "addressed"}));
    let bots = || set()["bots"].clone();
    let deploys = serde_json::json!(["Deploys"]);
    let mut program = started();
    until("the socket never came", || socket(&run).exists());
    // The bot's direct message is learned as it's named, and Ada's isn't.
    until("the bot was never learned", || bots() == deploys);
    // With both his direct messages named, it says it has none left to
    // learn, which the notices daemon waits on to let a bot it knew go.
    until("its naming never settled", || set()["learning"] == false);
    until("the bot was never kept", || known.exists());
    let mode = std::fs::metadata(&known).unwrap().permissions().mode() & 0o777;
    assert_eq!(mode, 0o600, "the file is his alone to read");
    program.stop();
    drop(program);
    let asked_of_the_bots = || {
        let heard = stand_in.heard();
        let of_it = |heard: &&super::Heard| heard.line.contains("conversations.info?channel=D5");
        heard.iter().filter(of_it).count()
    };
    let before = asked_of_the_bots();
    // Slack names its direct message no more, so the next knows it from
    // the file alone, at its first ask.
    BOT_NAMED.store(FAULTED, Ordering::SeqCst);
    let mut again = started();
    until("the socket never came back", || socket(&run).exists());
    assert_eq!(bots(), deploys, "the one started after didn't know it");
    // While Slack faults on the bot's direct message, which may pass,
    // its naming isn't done however many rounds ask: a round asks of it
    // at most twice.
    until("the bot's direct message was asked of no more", || {
        asked_of_the_bots() >= before + 3
    });
    assert_eq!(set()["learning"], true, "one still naming said it was done");
    // Once Slack says there's none such, which asking again won't
    // change, the naming settles without it.
    BOT_NAMED.store(GONE, Ordering::SeqCst);
    until("one refused a name for good never settled", || {
        set()["learning"] == false
    });
    again.stop();
    drop(again);
    // One given nowhere to keep them knows none.
    let mut bare = unreads(&stand_in, &path, &run);
    until("the socket never came a third time", || {
        socket(&run).exists()
    });
    until("Slack was never heard a third time", || {
        !listed(&run, "slack-recent").is_empty()
    });
    assert_eq!(bots(), serde_json::json!([]), "one with no file knew it");
    bare.stop();
    let _ = std::fs::remove_dir_all(folder);
    forget(&path);
}
