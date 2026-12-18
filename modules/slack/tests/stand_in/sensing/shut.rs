//! What is shut to every cell: a direct message, however Slack files
//! or letters it and whoever it is with; a conversation Slack won't say
//! the sort of; and every word of a message, of who said it and of its
//! channel's name, in anything the daemon writes or says.

use super::*;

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
fn what_waits_costs_slack_a_search_every_other_round_and_one_ask_of_a_conversation() {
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
    let searches = more.len();
    more.retain(|line| !line.contains("search.messages?"));
    assert_eq!(
        searches - more.len(),
        ROUNDS / 2,
        "over as many rounds, a daemon telling a cell what waits searches Slack for \
         the person's mentions every other round: {more:?}"
    );
    assert_eq!(
        more.len(),
        1,
        "and beyond that asks Slack what one telling no cell does and one thing \
         more: {more:?}"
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

/// The planted Slack, but answering of the channel `C9` when asked
/// what `C3` is.
fn astray(line: &str) -> String {
    if line.contains("conversations.info?channel=C3") {
        planted(&line.replace("channel=C3", "channel=C9"))
    } else {
        planted(line)
    }
}

#[test]
fn a_conversation_slack_answers_of_another_for_is_shut_and_said_by_its_id() {
    let stand_in = StandIn::new(astray);
    let sensing = Sensing::started("astray", &stand_in, "slack/harbour/channels/C3\n");
    until("the daemon never said its round's counts", || {
        sensing.journalled("1 Slack wouldn't read or kept failing on") == 1
    });
    // Some rounds more, so one read in a later round would show.
    let rounds = times(&stand_in.heard(), "client.counts");
    until("the daemon made no more rounds", || {
        times(&stand_in.heard(), "client.counts") >= rounds + 3
    });
    let heard = stand_in.heard();
    assert!(
        !read_for_a_cell(&heard, "C3"),
        "an answer naming another conversation than was asked of is Slack's word for \
         neither, so nothing of the one asked is read for a cell in any round: {heard:?}"
    );
    let journal = sensing.kept("journal");
    let astray = "<4>Slack, asked what the conversation C3 is, answered of another or named none";
    let said = journal.find(astray);
    let counted = journal.find("1 Slack wouldn't read or kept failing on");
    assert!(
        said.zip(counted)
            .is_some_and(|(said, counted)| said < counted),
        "it is said by the id asked, before the count that holds it with every other \
         reason, so a Slack whose answers changed shape shows as that: {journal}"
    );
    assert_eq!(
        sensing.journalled(astray),
        1,
        "and said once, however many rounds ask nothing of it after: {journal}"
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
        sensing.journalled("3 Slack wouldn't read or kept failing on"),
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
         lettered as a channel is and Slack, asked, would say it is one: {heard:?}"
    );
    assert_eq!(
        times(&heard, "conversations.info?channel=C7 "),
        0,
        "nor is Slack asked what it is, the list having said: {heard:?}"
    );
    assert_eq!(
        sensing.found(),
        handed,
        "and nothing of it was handed on but that it is direct"
    );
}

#[test]
fn no_word_of_a_message_shows_in_anything_the_daemon_writes_or_says() {
    let stand_in = StandIn::new(planted);
    let sensing = Sensing::started("plant", &stand_in, WANTS);
    until("what was read was never handed to the node", || {
        sensing.found() == handed()
    });
    // The receptor was said beside it, naming the change the message
    // links to, and the journal says how the round went.
    until("the receptor never named the change", || {
        sensing.kept("asked").contains("acme/wharf#7")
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
