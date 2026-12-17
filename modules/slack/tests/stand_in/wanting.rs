//! slack-unreads: what wants Joel held whole, each conversation named
//! once, a notice said by its history, the socket systemd hands it, and
//! a search asked over it.

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use super::{
    Running, StandIn, asked, credentials, forget, listed, socket, unreads, unreads_command,
    unreads_from, until, waiting, wants_joel,
};

#[test]
fn what_wants_joel_is_held_whole_each_conversation_named_once() {
    let stand_in = StandIn::new(wants_joel);
    let path = credentials("unreads");
    let run = path.with_extension("unreads");
    // Asked before, as when Slack refused the sign-in an earlier run had.
    std::fs::write(waiting(&run), "{}").unwrap();
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    until("Slack was never heard", || {
        !listed(&run, "slack-unread").is_empty()
    });
    // Slack answering, nothing waits on Joel's signing in.
    until("Joel was still asked to sign in", || {
        !waiting(&run).exists()
    });
    assert_eq!(
        listed(&run, "slack-unread"),
        [
            serde_json::json!({"id": "D1", "name": "Ada Lovelace", "kind": "dm", "count": 2,
                "link": "slack://channel?team=T1&id=D1", "latest": ""}),
            serde_json::json!({"id": "C2", "name": "#launcher", "kind": "mention", "count": 1,
                "link": "slack://channel?team=T1&id=C2", "latest": ""}),
            serde_json::json!({"id": "threads", "name": "Threads", "kind": "thread",
                "count": 3, "link": "slack://open?team=T1", "latest": ""}),
            serde_json::json!({"id": "C3", "name": "#random", "kind": "unread", "count": 0,
                "link": "slack://channel?team=T1&id=C3", "latest": ""}),
        ]
    );
    // What he read last, newest first, named as the unread are.
    assert_eq!(
        listed(&run, "slack-recent"),
        [
            serde_json::json!({"id": "C3", "name": "#random", "kind": "channel",
                "link": "slack://channel?team=T1&id=C3", "read": "1730200000.000100"}),
            serde_json::json!({"id": "D1", "name": "Ada Lovelace", "kind": "dm",
                "link": "slack://channel?team=T1&id=D1", "read": "1730100000.000100"}),
        ]
    );
    // Asked again and again, each conversation is named only once a run.
    let asked = |method: &str| {
        stand_in
            .heard()
            .iter()
            .filter(|heard| heard.line.contains(method))
            .count()
    };
    until("Slack wasn't asked again", || asked("client.counts") >= 4);
    program.stop();
    assert_eq!((asked("conversations.info"), asked("users.info")), (3, 1));
    let heard = stand_in.heard();
    assert!(
        heard.iter().all(|heard| heard.line.starts_with("GET /api/")
            && heard
                .headers
                .iter()
                .any(|header| header == "authorization: Bearer xoxc-mine"
                    || header == "Authorization: Bearer xoxc-mine")),
        "{heard:?}"
    );
    forget(&path);
}

/// Slack as it answers a search for "launcher" and what's around a
/// message, or that it's had too many searches, for "busy"; and what
/// wants Joel, as `wants_joel` does.
fn searching(line: &str) -> String {
    if line.contains("search.messages") && line.contains("query=busy") {
        r#"{"ok": false, "error": "ratelimited"}"#.into()
    } else if line.contains("search.messages") && line.contains("query=grace") {
        concat!(
            r#"{"ok": true, "messages": {"matches": [{"channel": {"id": "C1","#,
            r#""is_channel": true, "name": "launcher"}, "ts": "1730300002.000100","#,
            r#""user": "U8", "username": "grace", "text": "Grace was here","#,
            r#""permalink": "https://slack/p2"}]}}"#
        )
        .into()
    } else if line.contains("users.info?user=U8") {
        r#"{"ok": false, "error": "user_not_found"}"#.into()
    } else if line.contains("search.messages") {
        concat!(
            r#"{"ok": true, "messages": {"matches": [{"channel": {"id": "C1","#,
            r#""is_channel": true, "name": "launcher"}, "ts": "1730300000.000100","#,
            r#""user": "U9", "username": "ada", "text": "The launcher is fast","#,
            r#""permalink": "https://slack/p1"}]}}"#
        )
        .into()
    } else if line.contains("conversations.history") && line.contains("latest=") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "1730300000.000100", "user": "U9","#,
            r#""text": "The launcher is fast"}, {"ts": "1730299999.000100", "user": "U0","#,
            r#""text": "Is it?"}]}"#
        )
        .into()
    } else if line.contains("conversations.history") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "1730300000.000100", "user": "U9","#,
            r#""text": "The launcher is fast"}]}"#
        )
        .into()
    } else if line.contains("users.info?user=U9") {
        r#"{"ok": true, "user": {"id": "U9", "name": "ada", "profile": {"real_name": "Ada L"}}}"#
            .into()
    } else {
        wants_joel(line)
    }
}

/// Slack as it answers for #random's newest messages, a post and a reply
/// also sent to the channel, and what wants Joel, as `wants_joel` does.
fn posting(line: &str) -> String {
    if line.contains("conversations.history") && line.contains("channel=C3") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "1730300000.000100", "user": "U9","#,
            r#""text": "Lunch at noon?"}, {"ts": "1730299990.000100", "user": "U0","#,
            r#""subtype": "thread_broadcast", "thread_ts": "1730200000.000100","#,
            r#""text": "On it"}]}"#
        )
        .into()
    } else {
        wants_joel(line)
    }
}

/// Slack as it answers for what Joel set: #random to tell him every
/// message, #launcher only mentions, one since deleted, a group's
/// direct message and a person's every message too; the groups, one of
/// them his; #random's newest, a post that mentions that group, one
/// another's, one that names him by his id and one that names nobody;
/// further back, a post
/// whose thread was just replied to, and that thread's replies, one
/// mentioning each group; and what wants him, as `wants_joel` does.
fn setting(line: &str) -> String {
    if line.contains("users.prefs.get") {
        set_as("mentions_dms", "D2")
    } else if line.contains("users.info?user=U0") {
        concat!(
            r#"{"ok": true, "user": {"id": "U0", "name": "joel", "real_name": "Joel G","#,
            r#""profile": {"display_name": "Joel", "real_name": "Joel G"}}}"#
        )
        .into()
    } else if line.contains("usergroups.list") {
        concat!(
            r#"{"ok": true, "usergroups": [{"id": "S1", "date_delete": 0, "users": ["U0"]},"#,
            r#"{"id": "S2", "date_delete": 0, "users": ["U9"]}]}"#
        )
        .into()
    } else if line.contains("conversations.replies") && line.contains("channel=C3") {
        concat!(
            r#"{"ok": true, "messages": [{"ts": "1730200000.000100", "user": "U9","#,
            r#""thread_ts": "1730200000.000100", "text": "can you look?"},"#,
            r#"{"ts": "1730299995.000100", "user": "U9", "thread_ts": "1730200000.000100","#,
            r#""text": "<!subteam^S2> can you look too?"},"#,
            r#"{"ts": "1730300000.500100", "user": "U9", "thread_ts": "1730200000.000100","#,
            r#""text": "<!subteam^S1> can you look?"}]}"#
        )
        .into()
    } else if line.contains("conversations.history") && line.contains("channel=C3") {
        // Only a read further back than the newest reaches the thread.
        let further = concat!(
            r#", {"ts": "1730200000.000100", "user": "U9", "text": "can you look?","#,
            r#""thread_ts": "1730200000.000100", "latest_reply": "1730300000.500100"}"#
        );
        let newest = concat!(
            r#"{"ok": true, "messages": [{"ts": "1730300000.000100", "user": "U9","#,
            r#""text": "<!subteam^S1> lunch at noon?"}, {"ts": "1730299990.000100","#,
            r#""user": "U9", "text": "<!subteam^S2> standup moved"},"#,
            r#"{"ts": "1730299980.000100", "user": "U9", "text": "<@U0> the freeze is on"},"#,
            r#"{"ts": "1730299970.000100", "user": "U9", "text": "coffee is on"}"#
        );
        let more = if line.contains("limit=100") {
            further
        } else {
            ""
        };
        format!("{newest}{more}]}}")
    } else if line.contains("conversations.info?channel=C8") {
        concat!(
            r#"{"ok": true, "channel": {"id": "C8", "is_mpim": true,"#,
            r#""name": "mpdm-ada--grace--joel-1"}}"#
        )
        .into()
    } else if line.contains("conversations.info?channel=C9") {
        r#"{"ok": false, "error": "channel_not_found"}"#.into()
    } else {
        wants_joel(line)
    }
}

/// Slack's answer holding what Joel set: `unset` for a channel he set
/// nothing for, and beside the conversations `setting` says, one more
/// set to every message, by its id.
fn set_as(unset: &str, more: &str) -> String {
    let kept = serde_json::json!({
        "global": {"global_desktop": unset},
        "channels": {
            "C3": {"desktop": "everything", "muted": false},
            "C2": {"desktop": "mentions_dms"},
            "C9": {"desktop": "everything"},
            "C8": {"desktop": "everything"},
            "D1": {"desktop": "everything"},
            more: {"desktop": "everything"},
        },
    });
    serde_json::json!({"ok": true, "prefs": {"all_notifications_prefs": kept.to_string()}})
        .to_string()
}

/// Slack as `setting`, but for a channel he set nothing for telling him
/// every message, and the groups refused to this sign-in.
fn setting_all(line: &str) -> String {
    if line.contains("users.prefs.get") {
        set_as("everything", "D2")
    } else if line.contains("usergroups.list") {
        r#"{"ok": false, "error": "missing_scope"}"#.into()
    } else {
        setting(line)
    }
}

/// Slack as `setting`, but for one more channel he set to every
/// message, which it faults on naming.
fn setting_faulted(line: &str) -> String {
    if line.contains("users.prefs.get") {
        set_as("mentions_dms", "C7")
    } else if line.contains("conversations.info?channel=C7") {
        r#"{"ok": false, "error": "fatal_error"}"#.into()
    } else {
        setting(line)
    }
}

/// Slack as `setting`, but asking whoever reads his settings to leave
/// it alone a minute.
fn busy_with_settings(line: &str) -> String {
    if line.contains("users.prefs.get") {
        "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 60".into()
    } else {
        setting(line)
    }
}

/// What the daemon in `run` says of a notice from #random with these
/// words, once a round has named the channel.
fn random_posted(run: &std::path::Path, words: &str) -> serde_json::Value {
    let ask = serde_json::json!({"id": 9, "ask": "posted", "channel": "#random",
        "words": words, "at": 1_730_300_001_000_u64});
    until("#random was never named", || {
        asked(run, &ask)["error"]["code"] != "unknown"
    });
    asked(run, &ask)
}

#[test]
fn where_every_channel_tells_him_all_those_he_set_to_less_are_said() {
    let stand_in = StandIn::new(setting_all);
    let path = credentials("unreads-addressed-all");
    let run = path.with_extension("all");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    let set = asked(&run, &serde_json::json!({"id": 1, "ask": "addressed"}));
    assert_eq!(set["everyUnset"], true, "{set}");
    assert_eq!(set["notEvery"], serde_json::json!(["launcher"]), "{set}");
    assert_eq!(set["everyMessage"], serde_json::json!(["random"]), "{set}");
    // Groups Slack won't list cost none of that, and a post is then
    // told by his own id alone, the list not asked for again this hour.
    assert_eq!(set["names"][0], "Joel", "{set}");
    let group = random_posted(&run, "@devs lunch at noon?");
    assert_eq!(group["post"], true, "{group}");
    assert_eq!(group["named"], false, "{group}");
    let own = random_posted(&run, "@Joel the freeze is on");
    assert_eq!(own["named"], true, "{own}");
    asked(&run, &serde_json::json!({"id": 2, "ask": "addressed"}));
    let heard = stand_in.heard();
    let lists = heard
        .iter()
        .filter(|one| one.line.contains("usergroups.list"));
    assert_eq!(lists.count(), 1, "a refusal that lasts, asked again");
    program.stop();
    forget(&path);
}

#[test]
fn a_channel_slack_cant_name_now_fails_the_whole_read_and_is_asked_again() {
    let stand_in = StandIn::new(setting_faulted);
    let path = credentials("unreads-addressed-faulted");
    let run = path.with_extension("faulted");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    for id in [1, 2] {
        let set = asked(&run, &serde_json::json!({"id": id, "ask": "addressed"}));
        assert_eq!(set["error"]["code"], "refused", "{set}");
    }
    let heard = stand_in.heard();
    let times = |what: &str| heard.iter().filter(|one| one.line.contains(what)).count();
    assert_eq!(times("conversations.info?channel=C7"), 2, "kept as named");
    assert_eq!(times("usergroups.list"), 0, "his groups, the read failing");
    program.stop();
    forget(&path);
}

#[test]
fn a_wait_slack_asks_of_reading_what_he_set_costs_no_notice_its_answer() {
    let stand_in = StandIn::new(busy_with_settings);
    let path = credentials("unreads-addressed-rests");
    let run = path.with_extension("setrests");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    for id in [1, 2] {
        let set = asked(&run, &serde_json::json!({"id": id, "ask": "addressed"}));
        assert_eq!(set["error"]["code"], "refused", "{set}");
    }
    let post = random_posted(&run, "standup moved");
    assert_eq!(post["post"], true, "{post}");
    let heard = stand_in.heard();
    let prefs = heard
        .iter()
        .filter(|one| one.line.contains("users.prefs.get"));
    assert_eq!(prefs.count(), 1, "asked through the wait");
    program.stop();
    forget(&path);
}

#[test]
fn what_joel_set_in_slack_is_said_by_each_channels_name_and_his_own() {
    let stand_in = StandIn::new(setting);
    let path = credentials("unreads-addressed");
    let run = path.with_extension("addressed");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    // A post that mentions a group of his names him from the first
    // ask, his groups read for it, and one that mentions another's
    // doesn't; one that names him by his id needs no group.
    let his = random_posted(&run, "@devs lunch at noon?");
    assert_eq!(his["post"], true, "{his}");
    assert_eq!(his["named"], true, "{his}");
    let others = random_posted(&run, "@ops standup moved");
    assert_eq!(others["post"], true, "{others}");
    assert_eq!(others["named"], false, "{others}");
    let own = random_posted(&run, "@Joel the freeze is on");
    assert_eq!(own["named"], true, "{own}");
    // A thread's reply is no post, and found in the thread last replied
    // to, names him as a post does: by his group, not by another's.
    let reply = random_posted(&run, "@devs can you look?");
    assert_eq!(reply["post"], false, "{reply}");
    assert_eq!(reply["named"], true, "{reply}");
    let theirs = random_posted(&run, "@ops can you look too?");
    assert_eq!(theirs["post"], false, "{theirs}");
    assert_eq!(theirs["named"], false, "{theirs}");
    let set = asked(&run, &serde_json::json!({"id": 1, "ask": "addressed"}));
    assert_eq!(
        set["names"],
        serde_json::json!(["Joel", "joel", "Joel G"]),
        "{set}"
    );
    // The one since deleted, a group's and a person's are left out, and
    // one set to mentions is said only where every other tells him all.
    assert_eq!(set["everyMessage"], serde_json::json!(["random"]), "{set}");
    assert_eq!(set["everyUnset"], false, "{set}");
    assert_eq!(set["notEvery"], serde_json::json!([]), "{set}");
    // Asked again, a channel's name isn't asked of Slack again, and
    // what he set is.
    let again = asked(&run, &serde_json::json!({"id": 2, "ask": "addressed"}));
    assert_eq!(again["everyMessage"], set["everyMessage"], "{again}");
    let heard = stand_in.heard();
    let times = |what: &str| heard.iter().filter(|one| one.line.contains(what)).count();
    assert_eq!(times("users.prefs.get"), 2, "his settings");
    assert_eq!(times("conversations.info?channel=C9"), 1, "one gone");
    assert_eq!(times("usergroups.list"), 1, "his groups, within the hour");
    program.stop();
    forget(&path);
}

/// Slack as `setting`, but from the second read of what he set on,
/// #random is muted and he set nothing else.
fn muting(line: &str) -> String {
    static READS: AtomicUsize = AtomicUsize::new(0);
    if line.contains("users.prefs.get") && READS.fetch_add(1, Ordering::Relaxed) > 0 {
        let kept = serde_json::json!({
            "global": {"global_desktop": "mentions_dms"},
            "channels": {"C3": {"desktop": "everything", "muted": true}},
        });
        serde_json::json!({"ok": true, "prefs": {"all_notifications_prefs": kept.to_string()}})
            .to_string()
    } else {
        setting(line)
    }
}

#[test]
fn how_slack_has_a_channel_set_is_journalled_where_it_told_him_of_a_post_naming_nobody() {
    let stand_in = StandIn::new(muting);
    let path = credentials("unreads-set-said");
    let run = path.with_extension("said");
    // As `unreads` starts it, but for its journal kept in a file.
    let journal = run.with_extension("journal");
    let program = Command::new(env!("CARGO_BIN_EXE_slack-unreads"));
    let mut command = unreads_command(program, &stand_in, &path, &run);
    command.stderr(std::fs::File::create(&journal).expect("the journal's file is made"));
    let mut program = Running {
        child: command.spawn().expect("slack-unreads starts"),
        run: run.clone(),
    };
    until("the socket never came", || socket(&run).exists());
    let said = |words: &str| {
        let journal = std::fs::read_to_string(&journal).expect("the journal reads");
        journal.matches(words).count()
    };
    let told = |set: &str| {
        format!(
            "<5>Slack told Joel of a post that names nobody in the channel C3: it has it set \
             as {set}\n"
        )
    };
    let all = |counts: &str| {
        format!(
            "<5>Slack holds what Joel set under channels global: of the conversations that \
             aren't one person's, by what desktop is set to, {counts}; one he set nothing for \
             is set as global_desktop=mentions_dms\n"
        )
    };
    // Until what he set is read there's nothing to say of the channel.
    let plain = random_posted(&run, "coffee is on");
    assert_eq!(plain["post"], true, "{plain}");
    assert_eq!(plain["named"], false, "{plain}");
    assert_eq!(said("Slack told Joel"), 0, "said with nothing read");
    let addressed = serde_json::json!({"id": 1, "ask": "addressed"});
    asked(&run, &addressed);
    // A post that names him, one that mentions a group, which may be
    // his though it couldn't be read, and a thread's reply say nothing.
    random_posted(&run, "@devs lunch at noon?");
    random_posted(&run, "@ops standup moved");
    random_posted(&run, "@ops can you look too?");
    assert_eq!(said("Slack told Joel"), 0, "said of one that names someone");
    // Said once, however often such a post comes.
    for _ in 0..2 {
        random_posted(&run, "coffee is on");
    }
    let heard = told("desktop=everything muted=false");
    assert_eq!(said(&heard), 1, "how the channel is set");
    let first = all("everything 3 and 0 muted, mentions_dms 1 and 0 muted");
    assert_eq!(said(&first), 1, "how they're all set");
    // What he set is read at each ask, and said again only as it
    // changed: he's muted the channel since, and set nothing else.
    for _ in 0..2 {
        asked(&run, &addressed);
        random_posted(&run, "coffee is on");
    }
    let muted = told("desktop=everything muted=true");
    assert_eq!(said(&muted), 1, "how the channel is set now");
    assert_eq!(said("Slack told Joel"), 2, "said again unchanged");
    let second = all("everything 0 and 1 muted");
    assert_eq!(said(&second), 1, "how they're all set now");
    assert_eq!(said("Slack holds what Joel set"), 2, "said again unchanged");
    program.stop();
    forget(&path);
    let _ = std::fs::remove_file(&journal);
}

/// Slack as it asks to be left alone a minute by whoever asks for a
/// channel's newest few, as a notice's ask does, and answers what
/// wants Joel, as `wants_joel` does.
fn busy_with_history(line: &str) -> String {
    if line.contains("conversations.history") && line.contains("limit=15") {
        "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 60".into()
    } else {
        wants_joel(line)
    }
}

#[test]
fn a_wait_slack_asks_of_one_notices_ask_is_kept_by_the_next_notices_alone() {
    let stand_in = StandIn::new(busy_with_history);
    let path = credentials("unreads-posted-rests");
    let run = path.with_extension("rests");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    let code = |id: u64, ask: &str| {
        let ask = serde_json::json!({"id": id, "ask": ask, "channel": "#random",
            "words": "hi", "at": 1_730_300_001_000_u64});
        asked(&run, &ask)["error"]["code"].clone()
    };
    until("#random was never named", || code(1, "posted") != "unknown");
    assert_eq!(code(2, "posted"), "refused", "the next notice's");
    // What he set is another method's to limit, and is asked for.
    asked(&run, &serde_json::json!({"id": 3, "ask": "addressed"}));
    let heard = stand_in.heard();
    let times = |what: &str| heard.iter().filter(|one| one.line.contains(what)).count();
    assert_eq!(times("limit=15"), 1, "asked through the wait");
    assert_eq!(times("users.prefs.get"), 1, "held by a notice's wait");
    // What wants Joel is asked for all the same.
    let rounds = times("client.counts");
    until("the rounds rested too", || {
        let heard = stand_in.heard();
        heard
            .iter()
            .filter(|one| one.line.contains("client.counts"))
            .count()
            > rounds
    });
    program.stop();
    forget(&path);
}

/// Slack as `setting`, but asking whoever reads a thread's replies to
/// leave it alone a minute.
fn busy_with_threads(line: &str) -> String {
    if line.contains("conversations.replies") {
        "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 60".into()
    } else {
        setting(line)
    }
}

#[test]
fn a_wait_slack_asks_of_reading_a_thread_costs_no_post_its_answer() {
    let stand_in = StandIn::new(busy_with_threads);
    let path = credentials("unreads-replies-rest");
    let run = path.with_extension("replies");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    // Its thread can't be read, so a reply is said a reply and no more,
    // each time it's asked of.
    for _ in 0..2 {
        let reply = random_posted(&run, "@devs can you look?");
        assert_eq!(reply["post"], false, "{reply}");
        assert_eq!(reply["named"], false, "{reply}");
    }
    // A post is told all the same, and that it names him.
    let post = random_posted(&run, "@devs lunch at noon?");
    assert_eq!(post["post"], true, "{post}");
    assert_eq!(post["named"], true, "{post}");
    let heard = stand_in.heard();
    let threads = heard
        .iter()
        .filter(|one| one.line.contains("conversations.replies"));
    assert_eq!(threads.count(), 1, "asked through the wait");
    program.stop();
    forget(&path);
}

#[test]
fn a_notice_from_a_channel_is_said_a_post_or_a_reply_by_its_history() {
    let stand_in = StandIn::new(posting);
    let path = credentials("unreads-posted");
    let run = path.with_extension("posted");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    let posted = |id: u64, channel: &str, words: &str| {
        asked(
            &run,
            &serde_json::json!({"id": id, "ask": "posted", "channel": channel,
                "words": words, "at": 1_730_300_001_000_u64}),
        )
    };
    // Unknown until a round has named the channel.
    until("#random was never named", || {
        posted(1, "#random", "").get("error").is_none()
    });
    let post = |id: u64, channel: &str, words: &str| posted(id, channel, words)["post"].clone();
    assert_eq!(post(2, "#random", "Lunch at noon?"), true, "a post");
    assert_eq!(post(3, "random", "On it"), false, "a broadcast reply");
    assert_eq!(post(4, "#random", "sure"), false, "a thread's reply");
    let unknown = posted(5, "#nowhere", "hi");
    assert_eq!(unknown["error"]["code"], "unknown", "{unknown}");
    program.stop();
    forget(&path);
}

#[test]
fn a_socket_systemd_hands_it_is_the_one_it_answers_on() {
    // As systemd does for slack-unreads.socket: the socket is listened on
    // before the daemon runs, and handed to it as it starts, so the ask
    // that started it is answered. A daemon that made a socket of its own
    // would leave that ask on one nobody accepts from.
    let stand_in = StandIn::new(wants_joel);
    let path = credentials("unreads-handed");
    let run = path.with_extension("handed");
    std::fs::create_dir_all(socket(&run).parent().unwrap()).unwrap();
    let mut launcher = Command::new("systemd-socket-activate");
    launcher
        .arg(format!("--listen={}", socket(&run).display()))
        .arg(env!("CARGO_BIN_EXE_slack-unreads"));
    let mut program = unreads_from(launcher, &stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    let hello = asked(
        &run,
        &serde_json::json!({"id": 1, "ask": "hello", "version": 1}),
    );
    assert_eq!(hello["domain"], "slack");
    program.stop();
    forget(&path);
}

#[test]
fn a_search_asked_over_the_socket_says_each_message_and_what_is_around_it() {
    let stand_in = StandIn::new(searching);
    let path = credentials("unreads-search");
    let run = path.with_extension("search");
    let mut program = unreads(&stand_in, &path, &run);
    until("the socket never came", || socket(&run).exists());
    let hello = || {
        asked(
            &run,
            &serde_json::json!({"id": 1, "ask": "hello", "version": 1}),
        )
    };
    assert_eq!(hello()["domain"], "slack");
    // Starting until Slack is first asked, then answering.
    until("Slack never answered", || {
        hello()["sources"]["slack"] == "answering"
    });
    let found = asked(
        &run,
        &serde_json::json!({"id": 2, "ask": "search", "words": "launcher"}),
    );
    let record = &found["records"][0];
    assert_eq!(
        (
            &record["key"],
            &record["place"],
            &record["who"],
            &record["first"],
            &record["team"]
        ),
        (
            &serde_json::json!("slack-message:C1:1730300000.000100"),
            &serde_json::json!("#launcher"),
            // Named as a message held for Joel is, never by a handle.
            &serde_json::json!("Ada L"),
            &serde_json::json!("The launcher is fast"),
            // A match that doesn't say its workspace is the sign-in's.
            &serde_json::json!("T1")
        )
    );
    let near = asked(
        &run,
        &serde_json::json!({"id": 3, "ask": "around", "keys": [record["key"]]}),
    );
    let around: Vec<(&str, bool)> = near["records"][0]["around"]
        .as_array()
        .unwrap()
        .iter()
        .map(|one| {
            (
                one["text"].as_str().unwrap(),
                one["asked"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(around, [("Is it?", false), ("The launcher is fast", true)]);
    let busy = asked(
        &run,
        &serde_json::json!({"id": 4, "ask": "search", "words": "busy"}),
    );
    assert_eq!(busy["error"]["code"], "too-many");
    // Someone Slack won't name keeps their handle, and the search answers.
    let refused = asked(
        &run,
        &serde_json::json!({"id": 5, "ask": "search", "words": "grace"}),
    );
    assert_eq!(refused["records"][0]["who"], "grace", "{refused}");
    // Ada, named once, is never asked for again.
    asked(
        &run,
        &serde_json::json!({"id": 6, "ask": "search", "words": "launcher"}),
    );
    let asked_for_ada = stand_in
        .heard()
        .iter()
        .filter(|heard| heard.line.contains("users.info?user=U9"))
        .count();
    assert_eq!(asked_for_ada, 1, "{:?}", stand_in.heard());
    program.stop();
    // Still only reading.
    assert!(
        stand_in
            .heard()
            .iter()
            .all(|heard| heard.line.starts_with("GET /api/")),
        "{:?}",
        stand_in.heard()
    );
    forget(&path);
}
