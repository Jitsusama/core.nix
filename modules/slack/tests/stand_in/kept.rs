//! slack-unreads through a restart: a message Joel read in Slack is still
//! said done by the daemon started after it, as it was, from the file
//! its service names, and by one given no file isn't.

use std::os::unix::fs::PermissionsExt;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};

use super::{StandIn, credentials, forget, listed, socket, unreads, unreads_from, until};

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
