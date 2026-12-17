//! Whether a notice Slack's desktop app gave from a channel was one of
//! that channel's posts or a reply in a thread Joel follows, which is
//! kept for him (Joel, 2026-11-12: "i get major FOMO if I don't know").
//! In a channel he set to tell him every message a post is one of the
//! many he'd only like to know are there; in any other, Slack told him
//! of it because it names him, though its words may not show how. Both
//! come as "[<workspace>] in <channel>", so only the channel's history
//! tells them apart: a reply is never one of its
//! top-level messages, and a reply also sent to the channel is said as
//! one, a `thread_broadcast`, but is still a reply. Of the 36 such
//! replies on 2026-11-12, none was among the channel's posts.
//!
//! A reply may name him in a way its notice's words don't show, as a
//! post may: by a group he's in, or past where Slack cut its words. So
//! one that was no post is looked for among the replies (`found`): in
//! the channel's history where it was sent there too, and else in the
//! threads last replied to near when it came (`threads`), each read
//! with `conversations.replies` (replied.rs); found, it's told whether
//! it names him as a post is. Known wrong: a reply in a thread whose first post
//! is further back than the history read, or in one of more threads
//! replied to at once than are read, isn't found, and lies with no
//! sound as every such reply did before.

use serde_json::Value;

/// How far from when the notice came a post may be and still be the one
/// it told, in seconds: Slack tells a post within a second or two, and a
/// notice read from its queue a little later.
pub const NEAR: f64 = 120.0;

/// How many of a post's first letters and digits are matched against the
/// notice's, as Slack's notice may cut a long one short. A notice with
/// fewer that doesn't end as a cut one does wasn't cut, so they must be
/// the whole of a post to be it: a reply "ok" begins a post that opens
/// "okay", one a line long may open as the post it answers does, and a
/// notice that names no one sounds where this says it was a post.
const MATCHED: usize = 40;

/// The fewest letters and digits a notice that ends as a cut one does
/// may hold and be matched as a post's opening: one cut short is a line
/// or more, though signs, an address or emoji may leave it few letters,
/// and a reply "hmm…" is no opening of a post.
const FEW: usize = 20;

/// What Slack ends a notice it cut short with.
const CUT: char = '…';

/// How many threads replied to near a notice are read for its reply,
/// the last replied to first: more than these at once is rare, and
/// each is an ask of Slack before the notice's answer.
const THREADS: usize = 3;

/// How many of a channel's newest messages are read for the threads
/// replied to near a notice: a thread is replied to long after the
/// channel's newest few, and Slack answers this many in one ask.
const FURTHER: &str = "100";

/// How far past when a notice came a message may be stamped and still
/// be taken to have come before it, in seconds, for the two clocks.
const AHEAD: f64 = 1.0;

/// How many of a thread's replies are read from shortly before a
/// notice came: more in so short a while is rarer than the reply is
/// worth another ask.
const REPLIES: &str = "30";

/// Each top-level post `history`, Slack's `conversations.history`
/// answer for the channel, holds near `at`, in seconds since the epoch,
/// whose words are the notice's `words`, the text after its sender's
/// name; none, where the notice was a reply in a thread. They may be
/// several: the words are matched without whom they mention, so two
/// posts alike but for that are each the notice's, and which it was
/// can't be told.
pub fn posts<'a>(history: &'a Value, words: &str, at: f64) -> impl Iterator<Item = &'a Value> {
    told(history, words, at).filter(|message| !replied(message))
}

/// The reply `said` holds near `at` whose words are the notice's:
/// `said` is the channel's history, which holds those also sent to the
/// channel, or a thread's `conversations.replies` answer, which holds
/// its first post too, never taken for a reply. Short replies repeat
/// each other, "thanks" after "thanks", and only one of them names
/// him, so of several alike it's the one the notice trailed: the
/// newest that came no later than it, [`AHEAD`] allowed, and else the
/// first after. Known wrong: one that names him and is answered in
/// its own words before its notice comes is taken for that answer.
#[must_use]
pub fn reply<'a>(said: &'a Value, words: &str, at: f64) -> Option<&'a Value> {
    let when = |reply: &&Value| field(reply, "ts").parse::<f64>().unwrap_or_default();
    let alike = told(said, words, at).filter(|message| replied(message));
    let (before, after): (Vec<_>, Vec<_>) = alike.partition(|reply| when(reply) <= at + AHEAD);
    let newest = before
        .into_iter()
        .max_by(|one, other| when(one).total_cmp(&when(other)));
    newest.or_else(|| {
        after
            .into_iter()
            .min_by(|one, other| when(one).total_cmp(&when(other)))
    })
}

/// The threads of `history` a reply told at `at` may be in, by their
/// first posts' `ts`, as `conversations.replies` takes it: each whose
/// newest reply, `latest_reply`, came no longer than [`NEAR`] before
/// then, or since, the last replied to first, [`THREADS`] at most.
#[must_use]
pub fn threads(history: &Value, at: f64) -> Vec<&str> {
    let mut replied: Vec<(f64, &str)> = messages(history)
        .filter_map(|message| {
            let newest = field(message, "latest_reply").parse::<f64>().ok()?;
            let first = field(message, "ts");
            (newest >= at - NEAR && !first.is_empty()).then_some((newest, first))
        })
        .collect();
    replied.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    replied.truncate(THREADS);
    replied.into_iter().map(|(_, first)| first).collect()
}

/// The reply a notice from `channel`, by its id, that was none of
/// the posts in `history` was: one in `history`, sent to the
/// channel too, and else that of the first thread replied to near
/// `at` that holds one. `read` asks Slack by a method and its query,
/// none where it didn't answer: once for more of the channel's
/// history than `history` holds, since a thread's first post is
/// seldom among the newest few, and once for each thread read. None
/// for a notice with no letter or digit beside the names in it: any
/// reply near its time would be it, which is too little to sound on.
pub fn found(
    history: &Value,
    channel: &str,
    words: &str,
    at: f64,
    read: impl Fn(&str, &[(&str, &str)]) -> Option<Value>,
) -> Option<Value> {
    if letters(&unnamed(&unmarked_notice(words))).is_empty() {
        return None;
    }
    if let Some(sent) = reply(history, words, at) {
        return Some(sent.clone());
    }
    let further = [("channel", channel), ("limit", FURTHER)];
    let further = read("conversations.history", &further)?;
    let oldest = format!("{:.6}", at - NEAR);
    let of = |thread: &str| {
        let query = [
            ("channel", channel),
            ("ts", thread),
            ("oldest", oldest.as_str()),
            ("limit", REPLIES),
        ];
        let said = read("conversations.replies", &query)?;
        reply(&said, words, at).cloned()
    };
    threads(&further, at).into_iter().find_map(of)
}

/// The messages an answer of Slack's holds, none where it refused.
fn messages(said: &Value) -> impl Iterator<Item = &Value> {
    let held = said
        .get("messages")
        .and_then(Value::as_array)
        .filter(|_| said.get("ok").and_then(Value::as_bool) == Some(true));
    held.into_iter().flatten()
}

/// Each message `said` holds near `at`, in seconds since the epoch,
/// whose words are the notice's.
fn told<'a>(said: &'a Value, words: &str, at: f64) -> impl Iterator<Item = &'a Value> {
    let told = letters(&unnamed(&unmarked_notice(words)));
    let cut = words.trim_end().ends_with(CUT);
    messages(said).filter(move |message| {
        let when = field(message, "ts").parse::<f64>();
        let near = when.is_ok_and(|when| (when - at).abs() <= NEAR);
        let text = letters(&unnamed(&unmarked_post(field(message, "text"))));
        near && same(&text, &told, cut)
    })
}

/// Whether a message is a reply in a thread: one also sent to its
/// channel, a `thread_broadcast`, or one whose thread, `thread_ts`, is
/// another message's. A thread's first post names itself as its thread.
fn replied(message: &Value) -> bool {
    let thread = field(message, "thread_ts");
    let another = !thread.is_empty() && thread != field(message, "ts");
    another || field(message, "subtype") == "thread_broadcast"
}

/// Whether a post names Joel in Slack's own markup, which its notice's
/// words may not show: himself by his id, `me`, as `<@U1>`, or one of
/// the `groups` he's in by its id, as `<!subteam^S1|@devs>`. The notice
/// says a group by its handle and him by a name, and Slack hands some
/// sign-ins no group's handle, so only the post's text tells.
#[must_use]
pub fn names(post: &Value, me: &str, groups: &[String]) -> bool {
    let text = field(post, "text");
    let marked = |mark: &str| {
        text.match_indices(mark)
            .any(|(at, _)| text[at + mark.len()..].starts_with(['>', '|']))
    };
    let group = |id: &String| marked(&format!("<!subteam^{id}"));
    (!me.is_empty() && marked(&format!("<@{me}"))) || groups.iter().any(group)
}

/// Whether a post mentions any group at all, his or not.
#[must_use]
pub fn mentions_a_group(post: &Value) -> bool {
    field(post, "text").contains("<!subteam^")
}

/// A message's field as text, or none.
fn field<'a>(message: &'a Value, name: &str) -> &'a str {
    message
        .get(name)
        .and_then(Value::as_str)
        .unwrap_or_default()
}

/// Whether a post's letters are the notice's: all of them when the
/// notice holds fewer than [`MATCHED`], else its first [`MATCHED`], as
/// the notice may cut it short. One said `cut`, ending as a cut notice
/// does, is matched as a post's opening from [`FEW`] on. A post with
/// none, as a file's, matches only a notice with none.
fn same(post: &str, told: &str, cut: bool) -> bool {
    if told.is_empty() || post.is_empty() {
        return told.is_empty() && post.is_empty();
    }
    let whole = if cut { FEW } else { MATCHED };
    if told.chars().count() < whole {
        return post == told;
    }
    let first: String = told.chars().take(MATCHED).collect();
    post.starts_with(&first)
}

/// A post's text without Slack's markup: a mention, `<@U123>`, or one of
/// everyone, `<!here>`, goes, as the notice names them otherwise, and a
/// link, `<url|label>`, is its label, or its address with none. What
/// Slack escapes in a post's text, `&amp;`, `&lt;` and `&gt;`, is read
/// back, as the notices daemon asks with the signs themselves.
fn unmarked_post(text: &str) -> String {
    let mut plain = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('<') {
        plain.push_str(&rest[..open]);
        let Some(close) = rest[open..].find('>') else {
            rest = &rest[open..];
            break;
        };
        let inside = &rest[open + 1..open + close];
        if !inside.starts_with('@') && !inside.starts_with('!') {
            plain.push_str(inside.rsplit_once('|').map_or(inside, |(_, label)| label));
        }
        rest = &rest[open + close + 1..];
    }
    plain.push_str(rest);
    plain
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&")
}

/// A notice's words without those it names, `@ada`, as the post holds
/// them by their ids.
fn unmarked_notice(words: &str) -> String {
    words
        .split_whitespace()
        .filter(|word| !word.starts_with('@'))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Words without the emoji held by name, `:tada:`: a post holds each
/// so, and its notice shows one of Slack's own as a picture, which has
/// no letters, and one a workspace made by its name. Taken from both,
/// the two agree whichever it was.
fn unnamed(text: &str) -> String {
    let named = |name: &str| {
        let part = |one: char| one.is_ascii_lowercase() || one.is_ascii_digit();
        name.chars().any(|one| one.is_ascii_lowercase())
            && name.chars().all(|one| part(one) || "_+-'".contains(one))
    };
    let mut plain = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(':') {
        let after = &rest[open + 1..];
        match after.split_once(':') {
            Some((name, beyond)) if named(name) => {
                plain.push_str(&rest[..open]);
                rest = beyond;
            }
            _ => {
                plain.push_str(&rest[..=open]);
                rest = after;
            }
        }
    }
    plain.push_str(rest);
    plain
}

/// Only the letters and digits, lowered, so spacing, punctuation and an
/// ellipsis it was cut short with never keep two from matching.
fn letters(text: &str) -> String {
    text.chars()
        .filter(|one| one.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// When the notice came.
    const AT: f64 = 1_794_150_000.0;

    fn history(messages: &Value) -> Value {
        json!({"ok": true, "messages": messages})
    }

    /// Whether the notice was one of the channel's posts.
    fn posted(history: &Value, words: &str, at: f64) -> bool {
        posts(history, words, at).next().is_some()
    }

    #[test]
    fn posts_alike_but_for_whom_they_mention_are_each_the_notices() {
        let both = history(&json!([
            {"ts": "1794150001.000100", "text": "<!subteam^S2> the build failed"},
            {"ts": "1794149999.000100", "text": "<!subteam^S1> the build failed"},
            {"ts": "1794149998.000100", "text": "the build passed"},
        ]));
        let alike: Vec<_> = posts(&both, "@devs the build failed", AT).collect();
        assert_eq!(alike.len(), 2, "{alike:?}");
        assert!(alike.iter().all(|post| mentions_a_group(post)), "a group");
        let plain = posts(&both, "the build passed", AT).next().expect("a post");
        assert!(!mentions_a_group(plain), "no group read as one");
    }

    #[test]
    fn a_reply_is_found_in_its_thread_and_in_the_channel_where_sent_there_too() {
        // A thread as `conversations.replies` gives it: its first post,
        // then each reply.
        let first = "1794149950.000100";
        let thread = history(&json!([
            {"ts": first, "thread_ts": first, "text": "<@U1> the build failed",
             "latest_reply": "1794150000.000100"},
            {"ts": "1794149960.000100", "thread_ts": first, "text": "<!subteam^S1> thanks"},
            {"ts": "1794149990.000100", "thread_ts": first, "text": "looking"},
            {"ts": "1794150000.000100", "thread_ts": first, "text": "thanks"},
            {"ts": "1794150003.000100", "thread_ts": first, "text": "the build failed"},
        ]));
        // Its first post, worded alike and as near, is no reply.
        let found = reply(&thread, "the build failed", AT).expect("the reply");
        assert!(!names(found, "U1", &[]), "its first post read as a reply");
        assert!(!posted(&thread, "looking", AT), "a reply read as a post");
        assert_eq!(reply(&thread, "on it", AT), None, "words no reply holds");
        // Of two alike it's the one the notice trailed: the one that
        // mentions his group at its own time, the plain one at its own.
        let group = |at: f64| reply(&thread, "thanks", at).is_some_and(mentions_a_group);
        assert!(
            group(1_794_149_961.0),
            "the mention's notice read as its echo's"
        );
        assert!(!group(AT), "an echo's notice read as the mention's");
        // A stamp a little after the notice is the clocks', not another's.
        assert!(
            !group(1_794_149_999.5),
            "an echo stamped just after its notice"
        );
        // And with none before the notice, the first after is it.
        assert!(
            group(1_794_149_955.0),
            "none before, and the first after not taken"
        );
        // One also sent to the channel is a reply in its history.
        let channel = history(&json!([
            {"ts": "1794150000.000100", "subtype": "thread_broadcast",
             "thread_ts": "1794140000.000100", "text": "<@U1> on it"},
            {"ts": "1794149999.000100", "text": "on it"},
        ]));
        let sent = reply(&channel, "@ada on it", AT).expect("the one sent there");
        assert!(names(sent, "U1", &[]), "a post read as a reply");
        let refused = json!({"ok": false, "messages": thread["messages"]});
        assert_eq!(
            reply(&refused, "looking", AT),
            None,
            "a refusal held a reply"
        );
    }

    #[test]
    fn a_reply_is_looked_for_in_the_threads_replied_to_until_one_holds_it() {
        let asked = std::cell::RefCell::new(Vec::new());
        let parent = |ts: &str, newest: &str| json!({"ts": ts, "latest_reply": newest});
        let read = |method: &str, query: &[(&str, &str)]| {
            let of = |key: &str| {
                query
                    .iter()
                    .find(|(name, _)| *name == key)
                    .map(|(_, to)| *to)
            };
            asked.borrow_mut().push(format!("{method} {query:?}"));
            match (method, of("ts")) {
                ("conversations.history", _) => Some(history(&json!([
                    parent("1794140001.000100", "1794150001.000100"),
                    parent("1794140002.000100", "1794150000.000100"),
                    parent("1794140003.000100", "1794149999.000100"),
                ]))),
                // The thread last replied to can't be read, the next
                // holds other words, and the third holds the reply.
                (_, Some("1794140001.000100")) => None,
                (_, Some(thread)) => {
                    let text = match thread {
                        "1794140002.000100" => "looking",
                        _ => "<!subteam^S1> on it",
                    };
                    Some(history(&json!([
                        {"ts": thread, "thread_ts": thread, "text": "on it"},
                        {"ts": "1794150000.000100", "thread_ts": thread, "text": text},
                    ])))
                }
                _ => None,
            }
        };
        let newest = history(&json!([{"ts": "1794149000.000100", "text": "hello"}]));
        let held = found(&newest, "C3", "@devs on it", AT, read).expect("the reply");
        assert!(mentions_a_group(&held), "not the third thread's: {held:?}");
        let wanted = [
            r#"conversations.history [("channel", "C3"), ("limit", "100")]"#.to_owned(),
            thread_asked("1794140001.000100"),
            thread_asked("1794140002.000100"),
            thread_asked("1794140003.000100"),
        ];
        assert_eq!(*asked.borrow(), wanted, "what was asked of Slack");
        // One sent to the channel too is in hand: nothing more is asked.
        asked.borrow_mut().clear();
        let sent = history(&json!([{"ts": "1794150000.000100", "text": "<@U1> on it",
            "subtype": "thread_broadcast", "thread_ts": "1794140000.000100"}]));
        let held = found(&sent, "C3", "@ada on it", AT, read);
        assert!(held.is_some(), "one sent to the channel too wasn't found");
        assert_eq!(
            *asked.borrow(),
            Vec::<String>::new(),
            "asked for one in hand"
        );
        // One with no word but a name is any reply near it, so none.
        let wordless = found(&sent, "C3", "@ada", AT, read);
        assert_eq!(wordless, None, "told by its time alone");
        let none = Vec::<String>::new();
        assert_eq!(*asked.borrow(), none, "asked for no words");
    }

    /// How a thread's replies near [`AT`] are asked for.
    fn thread_asked(thread: &str) -> String {
        let query = [
            ("channel", "C3"),
            ("ts", thread),
            ("oldest", "1794149880.000000"),
            ("limit", "30"),
        ];
        format!("conversations.replies {query:?}")
    }

    #[test]
    fn the_threads_replied_to_near_a_notice_are_the_last_few_newest_first() {
        let parent = |ts: &str, newest: &str| json!({"ts": ts, "latest_reply": newest});
        let channel = history(&json!([
            {"ts": "1794149000.000100", "text": "no thread"},
            parent("1794140001.000100", "1794149880.000100"),
            parent("1794140002.000100", "1794150300.000100"),
            parent("1794140003.000100", "1794149879.000100"),
            parent("1794140004.000100", "1794150000.000100"),
            parent("1794140005.000100", "1794149990.000100"),
            parent("1794140006.000100", "soon"),
        ]));
        // One last replied to longer before than a notice may trail its
        // message is left out, and of the rest only the newest few.
        let near = [
            "1794140002.000100",
            "1794140004.000100",
            "1794140005.000100",
        ];
        assert_eq!(threads(&channel, AT), near);
        let refused = json!({"ok": false, "messages": channel["messages"]});
        assert_eq!(threads(&refused, AT), Vec::<&str>::new());
    }

    #[test]
    fn a_post_names_him_by_his_id_or_a_group_of_his_in_slacks_markup() {
        let named = |text: &str| {
            let groups = ["S1".to_owned(), "S22".to_owned()];
            names(&json!({"text": text}), "U1", &groups)
        };
        assert!(named("<@U1> the deploy is out"), "his id");
        assert!(named("the deploy is out <@U1|ada>"), "his id with a name");
        assert!(named("<!subteam^S22|@devs> the deploy is out"), "a group");
        assert!(named("<!subteam^S1> the deploy is out"), "a group, bare");
        // Another's id that only begins as his, a group he isn't in,
        // and his id as plain words name him in nothing.
        for other in [
            "<@U12> hi",
            "<!subteam^S2|@ops> hi",
            "<!subteam^S222> hi",
            "U1 S1",
        ] {
            assert!(!named(other), "{other:?} read as naming him");
        }
        // With nobody known signed in, an empty id matches no mention.
        assert!(!names(&json!({"text": "<@> <@|x>"}), "", &[]), "nobody");
    }

    #[test]
    fn a_post_with_the_notices_words_near_its_time_is_a_post() {
        let said = history(&json!([{"ts": "1794149998.000100", "text": "lunch at noon?"}]));
        assert!(posted(&said, "lunch at noon?", AT), "the post was missed");
    }

    #[test]
    fn words_not_among_the_posts_are_a_replys() {
        let said = history(&json!([{"ts": "1794149998.000100", "text": "lunch at noon?"}]));
        let reply = posted(&said, "sure, see you there", AT);
        assert!(!reply, "a reply read as a post");
    }

    #[test]
    fn a_short_reply_is_no_post_that_only_begins_with_its_words() {
        let said = history(&json!([
            {"ts": "1794149998.000100", "text": "okay, the deploy is starting"},
            {"ts": "1794149997.000100", "text": "thanks all, closing this out"},
            {"ts": "1794149996.000100", "text": "10 minutes to the freeze"},
            {"ts": "1794149995.000100",
             "text": "the freeze is on now, hold your merges until it lifts"},
        ]));
        // The last is a line long, and opens as the post it answers.
        let long = "the freeze is on now, hold your merges";
        for reply in ["ok", "thanks", "+1", long] {
            assert!(!posted(&said, reply, AT), "{reply:?} read as a post");
        }
        // The whole of a short post is still that post.
        assert!(posted(&said, "Thanks all, closing this out!", AT), "missed");
    }

    #[test]
    fn an_emoji_the_post_holds_by_name_keeps_no_short_post_from_matching() {
        let said = history(&json!([
            {"ts": "1794149998.000100", "text": "ok :thumbsup:"},
            {"ts": "1794149997.000100", "text": "shipped :ship-it: at 10:30"},
        ]));
        // One of Slack's own comes as a picture, a workspace's by name.
        for notice in ["ok 👍", "shipped :ship-it: at 10:30"] {
            assert!(posted(&said, notice, AT), "{notice:?} missed its post");
        }
        assert!(
            !posted(&said, "shipped at 11:30", AT),
            "a time read as an emoji"
        );
    }

    #[test]
    fn a_reply_also_sent_to_the_channel_is_still_a_reply() {
        let said = history(&json!([{"ts": "1794149998.000100", "text": "on it",
            "subtype": "thread_broadcast", "thread_ts": "1794140000.000100"}]));
        let reply = posted(&said, "on it", AT);
        assert!(!reply, "a broadcast reply read as a post");
    }

    #[test]
    fn a_post_starting_a_thread_is_still_a_post() {
        let said = history(&json!([{"ts": "1794149998.000100", "text": "deploy?",
            "thread_ts": "1794149998.000100"}]));
        let post = posted(&said, "deploy?", AT);
        assert!(post, "a thread's first post was missed");
    }

    #[test]
    fn the_same_words_long_before_are_not_the_post_it_told() {
        let said = history(&json!([{"ts": "1794149000.000100", "text": "+1"}]));
        assert!(!posted(&said, "+1", AT), "an old post matched");
    }

    #[test]
    fn a_mention_and_a_link_read_as_slack_writes_them() {
        let text = "<@U123> see <https://example.com/a|the doc> now";
        let said = history(&json!([{"ts": "1794149999.000100", "text": text}]));
        let post = posted(&said, "@ada see the doc now", AT);
        assert!(post, "markup kept it from matching");
        // A group's handle, which the notice's words name him by no more
        // than the post's do, and what Slack escapes in a post's text.
        let text = "<!subteam^S1|@devs> ci &amp; deploy are &lt;green&gt;";
        let said = history(&json!([{"ts": "1794149999.000100", "text": text}]));
        let post = posted(&said, "@devs ci & deploy are <green>", AT);
        assert!(post, "a group's handle or an escape kept it from matching");
    }

    #[test]
    fn a_long_post_cut_short_by_the_notice_is_a_post() {
        let text = "the deploy is out to every region and the canary looks clean so far";
        let said = history(&json!([{"ts": "1794149999.000100", "text": text}]));
        let cut = "the deploy is out to every region and the canary looks…";
        assert!(posted(&said, cut, AT), "a cut-short notice was missed");
        // One cut where it holds fewer letters is still the post's
        // opening by how it ends; the same words ending as no cut one
        // does are a reply's, and a few letters cut are no opening.
        let fewer = "the deploy is out to every region and the canary";
        assert!(posted(&said, &format!("{fewer}…"), AT), "a shorter cut");
        assert!(!posted(&said, fewer, AT), "an uncut opening read as a post");
        assert!(!posted(&said, "the deploy…", AT), "a few letters cut");
    }

    #[test]
    fn a_post_with_no_words_matches_by_its_time_alone() {
        let said = history(&json!([{"ts": "1794149999.000100", "text": ""}]));
        assert!(posted(&said, "", AT), "a file's post was missed");
        let reply = posted(&said, "a reply", AT);
        assert!(!reply, "a reply matched a wordless post");
    }

    #[test]
    fn an_answer_slack_refused_holds_no_post() {
        let refused = posted(&json!({"ok": false}), "lunch", AT);
        assert!(!refused, "a refusal held a post");
    }
}
