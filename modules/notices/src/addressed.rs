//! Whether a chat program's notice is to Joel himself, so it's heard, a
//! reply in a thread he follows, so it's kept for him without a sound,
//! or one of the many he'd only like to know are there, so it's counted
//! without a card or a sound. Joel, 2026-11-12: "the slack sound is the
//! only way i notice, i don't like it, but I get major FOMO if I don't
//! know". Slack's desktop app says a direct message as "[<workspace>]
//! from <person>" and a channel's as "[<workspace>] in <channel>", its
//! words as "<person>: <text>", and the same for a post and a reply in a
//! thread. It sends a channel's notice only for a mention, a thread Joel
//! follows, or a channel he set to tell him every message. Someone is
//! stuck until he answers only where they wrote to him or named him, so
//! only that sounds (2026-12-15, of the rule that only what waits on him
//! rings: "let's build it and iterate as we go along"): a channel's
//! notice whose words name him, or everyone there, is a mention, and any
//! other from a channel he didn't set to every message is a reply in a
//! thread he follows. In the week before, 381 of Slack's 505 knocks were
//! channel notices and at most 5 of them named him. The names and the
//! channels are read from what he set in the program itself, which its
//! daemon says where it has one to ask (`set`), so nobody types them
//! (2026-12-15, asked why channel names were typed into a list at all);
//! with them it says whose direct messages are a bot's, as it learns
//! them. The machine may still give names, bots and channels, since
//! core names no one, and both are held to. Inside
//! the channels he set to every message, a post and a reply in a thread
//! he follows read alike, so where the sender's daemon can say which
//! from the channel's history (`posted`), it's asked, and a reply stands
//! as any other thread's (2026-11-12: 36 such replies went silent).
//!
//! The daemon is asked of any other channel's notice that names no one
//! too. Slack tells him of a post there only for a mention or a word he
//! asked to hear of, so a notice that was one of the channel's posts
//! names him in a way its words don't show, as by a group's handle or
//! past where Slack cut them short, and is to him. A reply the daemon
//! finds in its thread and says names him so is to him too, in any
//! channel; any other reply, or no answer, leaves it the reply it
//! read as.
//!
//! A group's direct message comes worded as a channel's, "in" its people
//! or its title, with no `#`, as a private channel's does. One named by
//! its people, a list, is known for a group's, and is to him as one
//! person's is.
//!
//! Known wrong, each reading as a thread's reply and making no sound: a
//! mention by a group's handle that isn't among his names, or one past
//! where Slack cut a long notice's words short, inside a thread's reply
//! the daemon doesn't find, as one in a thread begun further back than
//! it reads; a post or a reply that names him so
//! with no other word, which isn't asked of, or whose notice words a
//! name otherwise than the channel's history holds it, as one of two
//! words; and a direct message in a group that has a title, which
//! can't be told from a private channel's notice, and which the
//! sender's daemon knows by its people. And one that sounds wrongly: the ask names a channel
//! with no workspace, so where two workspaces hold a channel of one
//! name, the daemon's one may answer for the other's.

use serde::Deserialize;

/// What's to Joel, for one sender, as the machine gives it.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Addressed {
    /// The names he's mentioned by, as his display name and his handle:
    /// a mention reads as one of them. One given with its `@` is read
    /// without it, and one that holds nothing is none.
    pub names: Vec<String>,
    /// Those whose direct messages are a program's, not a person's.
    pub bots: Vec<String>,
    /// The channels he set to tell him every message, without the `#`.
    pub every_message: Vec<String>,
    /// The socket of the sender's daemon that says whether a channel's
    /// notice was a post, from the runtime folder where it isn't
    /// absolute, as `daemons/slack-unreads.sock`; none to ask none.
    pub posted: Option<String>,
    /// What that daemon last said he set in the program itself: nothing
    /// until it has, when only what the machine gives is held to.
    #[serde(skip)]
    pub set: Set,
}

/// What Joel set in a chat program itself, as its daemon reads it there
/// and answers `addressed` with.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Set {
    /// The names a mention of him reads as.
    pub names: Vec<String>,
    /// The channels he set to tell him every message, without the `#`.
    pub every_message: Vec<String>,
    /// Whether a channel he set nothing for tells him every message.
    pub every_unset: bool,
    /// Where one does, the channels he set to tell him less.
    pub not_every: Vec<String>,
    /// Those whose direct messages are a program's, as far as the
    /// daemon has learned them.
    pub bots: Vec<String>,
}

/// What's asked of the sender's daemon of a channel's notice that names
/// no one: whether it was a post there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Asked {
    /// The daemon's socket, as `posted` gives it.
    pub socket: String,
    /// The channel, without its `#`.
    pub channel: String,
    /// The notice's words after its sender's name.
    pub words: String,
}

/// The words that name everyone in a channel with him, without the `@`.
const EVERYONE: [&str; 3] = ["here", "channel", "everyone"];

/// How a notice stands to him.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum To {
    /// It's to him, and someone may be stuck until he answers: a person's
    /// direct message, or a mention.
    Him,
    /// A reply in a thread he follows: his to read, with no one waiting
    /// on him for it.
    Followed,
    /// One of a channel's every message, or a program's direct one.
    Batched,
}

impl Addressed {
    /// How a notice from this sender stands, by its summary and words.
    /// One in a shape this doesn't know is to him, as staying silent on
    /// one he'd want costs more than hearing one he wouldn't. So is a
    /// channel's where the machine gives none of his names, since a
    /// mention can't then be told from a thread's reply, and so is one
    /// from a group named by its people, which is a direct message.
    pub fn to(&self, summary: &str, body: &str) -> To {
        let Some(said) = said(summary) else {
            return To::Him;
        };
        if said.starts_with("from ") {
            return if self.from_a_bot(summary) {
                To::Batched
            } else {
                To::Him
            };
        }
        let Some(place) = said.strip_prefix("in ") else {
            return To::Him;
        };
        if self.mentions(body) {
            To::Him
        } else if self.every(place) {
            To::Batched
        } else if people(place) {
            To::Him
        } else {
            self.replied()
        }
    }

    /// His names as a mention holds them, each without an `@` it was
    /// given with, and none that holds nothing: an empty one would make
    /// every lone `@` a mention, and one that can match nothing would
    /// still count as a name given. They're the machine's and those he
    /// goes by in the program itself, together.
    fn names(&self) -> impl Iterator<Item = &str> {
        self.names
            .iter()
            .chain(&self.set.names)
            .map(|name| name.trim().trim_start_matches('@'))
            .filter(|name| !name.is_empty())
    }

    /// Whether a place tells him every message: a channel the machine
    /// gives, or one he set so in the program itself, which where a
    /// channel he set nothing for tells him all is any but those he set
    /// to less. A group's direct message named by its people is no
    /// channel he set nothing for: the program's daemon names it in
    /// neither list, and it's to him.
    fn every(&self, place: &str) -> bool {
        let channel = place.trim_start_matches('#');
        let among = |channels: &[String]| channels.iter().any(|one| one == channel);
        let set = if self.set.every_unset {
            !people(place) && !among(&self.set.not_every)
        } else {
            among(&self.set.every_message)
        };
        set || among(&self.every_message)
    }

    /// How a channel's notice that is a reply in a thread he follows
    /// stands, as one from a channel he reads every message of does once
    /// its sender's daemon said it wasn't a post: his to read with no
    /// sound, or to him where the machine gives none of his names, since
    /// a mention can't then be told from such a reply.
    pub fn replied(&self) -> To {
        if self.names().next().is_none() {
            To::Him
        } else {
            To::Followed
        }
    }

    /// Whether a notice is a direct message from a bot, one the machine
    /// gives or one the program's daemon learned, by its sender's name
    /// whole and as written.
    pub fn from_a_bot(&self, summary: &str) -> bool {
        let said = summary.strip_prefix('[');
        let said = said.and_then(|rest| rest.split_once("] "));
        let from = said.and_then(|(_, said)| said.strip_prefix("from "));
        let mut bots = self.bots.iter().chain(&self.set.bots);
        from.is_some_and(|from| bots.any(|bot| bot == from))
    }

    /// How a channel's notice asked of stands once its sender's daemon
    /// said whether it was one of the channel's posts, `post`, or none
    /// where it couldn't say. Where he reads every message, a post is
    /// one of the many and any other a reply in a thread he follows.
    /// Anywhere else a post is one he was told of for a reason its words
    /// don't show, so it's to him, and any other stays the reply it read
    /// as: no answer never makes one louder there, nor quieter.
    pub fn told(&self, summary: &str, body: &str, post: Option<bool>) -> To {
        match (self.to(summary, body), post) {
            (To::Batched, Some(true)) => To::Batched,
            (To::Batched, _) => self.replied(),
            (To::Followed, Some(true)) => To::Him,
            (to, _) => to,
        }
    }

    /// What to ask of a channel's notice only the channel's history can
    /// tell of, where there's a daemon to ask: one `to` batches from a
    /// channel he reads every message of, which may be a reply in a
    /// thread he follows, and one it reads as such a reply, which may be
    /// a post that names him. None for any other, nor for a group's
    /// direct message, which the daemon knows by other names than its
    /// notice says. None either for one read as a reply whose words,
    /// the names in them aside, hold no letter or digit: the daemon
    /// could tell it from a post by its time alone, which is too little
    /// to sound on. The words asked with are the plain ones its markup
    /// reads as, `&` for `&amp;`, as the channel's history holds them.
    pub fn asks(&self, summary: &str, body: &str) -> Option<Asked> {
        let socket = self.posted.clone()?;
        let (_, said) = summary.strip_prefix('[')?.split_once("] ")?;
        let place = said.strip_prefix("in ")?;
        let channel = place.trim_start_matches('#');
        let words = body.split_once(": ").map_or(body, |(_, words)| words);
        let words = crate::body::read(words).plain;
        let unsure = match self.to(summary, body) {
            To::Batched => true,
            To::Followed => worded(&words),
            To::Him => false,
        };
        if people(place) || !unsure {
            return None;
        }
        Some(Asked {
            socket,
            channel: channel.to_owned(),
            words,
        })
    }

    /// Whether its words name him, or everyone there with him, in any
    /// case: a name the machine gives in one case and Slack writes in
    /// another would else read as a thread's reply, and go unheard.
    fn mentions(&self, body: &str) -> bool {
        let body = body.to_lowercase();
        let named = |name: &str| {
            let name = format!("@{}", name.to_lowercase());
            body.match_indices(&name).any(|(at, found)| {
                let mut after = body[at + found.len()..].chars();
                match after.next() {
                    Some(next) if next.is_alphanumeric() => false,
                    // A full stop or an underscore goes on a longer name
                    // only where a letter or a digit follows it; any
                    // other is the sentence's own, as in "thanks @ada."
                    Some('.' | '_') => !after.next().is_some_and(char::is_alphanumeric),
                    _ => true,
                }
            })
        };
        self.names().any(&named) || EVERYONE.into_iter().any(named)
    }
}

/// Whether a place a notice says it's "in" is the people of a group's
/// direct message: no channel's name holds a comma, so a list with no
/// `#` before it is one.
/// What a notice's summary says after its workspace, or none for one
/// that names no workspace.
fn said(summary: &str) -> Option<&str> {
    let rest = summary.strip_prefix('[')?;
    rest.split_once("] ").map(|(_, said)| said)
}

/// Whether a summary is a direct message's or a channel's, the shapes
/// this knows, so the notices that share it are of one conversation:
/// two in any other shape under one title may be unrelated.
pub fn conversation(summary: &str) -> bool {
    said(summary).is_some_and(|said| said.starts_with("from ") || said.starts_with("in "))
}

fn people(place: &str) -> bool {
    !place.starts_with('#') && place.contains(", ")
}

/// Whether a notice's words hold a letter or a digit outside the names
/// in them and the emoji said by name, `:tada:`, as the sender's daemon
/// matches a post by those alone.
fn worded(words: &str) -> bool {
    let emoji = |word: &str| word.len() > 2 && word.starts_with(':') && word.ends_with(':');
    words
        .split_whitespace()
        .filter(|word| !word.starts_with('@') && !emoji(word))
        .any(|word| word.chars().any(char::is_alphanumeric))
}

#[cfg(test)]
mod tests {
    use super::*;
    use To::{Batched, Followed, Him};

    /// How a notice stands to Ada, who set two channels to tell her every
    /// message.
    fn to(summary: &str, body: &str) -> To {
        let ada = Addressed {
            names: vec!["ada".into(), "ada.l".into()],
            bots: vec!["Merge Bot".into()],
            every_message: vec!["busy".into(), "team chat".into()],
            ..Addressed::default()
        };
        ada.to(summary, body)
    }

    /// One the machine gives nothing of, who set this in the program.
    fn set(said: &str) -> Addressed {
        Addressed {
            set: serde_json::from_str(said).expect("it reads"),
            ..Addressed::default()
        }
    }

    #[test]
    fn what_he_set_in_the_program_itself_is_held_to_with_nothing_typed() {
        let ada = set(r#"{"names": ["Ada L"], "everyMessage": ["busy"]}"#);
        assert_eq!(ada.to("[work] in #busy", "Grace: lunch?"), Batched);
        assert_eq!(ada.to("[work] in #busy", "Grace: @Ada L lunch?"), Him);
        // A name read makes a reply tellable from a mention, as one
        // given does.
        assert_eq!(ada.to("[work] in #quiet", "Grace: done"), Followed);
        let unset = Addressed::default();
        assert_eq!(unset.to("[work] in #busy", "Grace: lunch?"), Him);
    }

    #[test]
    fn where_every_channel_tells_him_all_only_one_he_set_to_less_is_not_of_the_many() {
        let said = r#"{"names": ["ada"], "everyUnset": true, "notEvery": ["quiet"],
            "everyMessage": ["busy"]}"#;
        let ada = set(said);
        assert_eq!(ada.to("[work] in #busy", "Grace: lunch?"), Batched);
        assert_eq!(ada.to("[work] in #other", "Grace: lunch?"), Batched);
        assert_eq!(ada.to("[work] in #quiet", "Grace: done"), Followed);
        // A group's direct message is none of his channels, set or not.
        assert_eq!(
            ada.to("[work] in Grace Hopper, Alan Kay", "Grace: now?"),
            Him
        );
    }

    #[test]
    fn what_the_machine_gives_and_what_he_set_are_both_held_to() {
        let ada = Addressed {
            names: vec!["ada".into()],
            every_message: vec!["typed".into()],
            ..set(r#"{"names": ["Ada L"], "everyMessage": ["busy"]}"#)
        };
        assert_eq!(ada.to("[work] in #typed", "Grace: lunch?"), Batched);
        assert_eq!(ada.to("[work] in #busy", "Grace: lunch?"), Batched);
        assert_eq!(ada.to("[work] in #busy", "Grace: @ada lunch?"), Him);
        assert_eq!(ada.to("[work] in #quiet", "Grace: @Ada L?"), Him);
    }

    #[test]
    fn a_persons_direct_message_is_to_him_and_a_bots_is_batched() {
        assert_eq!(to("[work] from Grace Hopper", "hi"), Him);
        assert_eq!(to("[work] from Merge Bot", "merged"), Batched);
    }

    #[test]
    fn a_bot_the_programs_daemon_learned_is_batched_as_one_the_machine_gives() {
        let learned = Addressed {
            bots: vec!["Merge Bot".into()],
            set: Set {
                bots: vec!["Deploys".into()],
                ..Set::default()
            },
            ..Addressed::default()
        };
        assert_eq!(learned.to("[work] from Deploys", "shipped"), Batched);
        assert_eq!(learned.to("[work] from Merge Bot", "merged"), Batched);
        assert_eq!(learned.to("[work] from Deploys Team", "hi"), Him);
        assert_eq!(learned.to("[work] from deploys", "hi"), Him);
    }

    #[test]
    fn a_channel_that_tells_every_message_is_batched_unless_it_names_him() {
        assert_eq!(to("[work] in #busy", "Grace: lunch?"), Batched);
        assert_eq!(to("[work] in team chat", "Grace: lunch?"), Batched);
        assert_eq!(to("[work] in #busy", "Grace: @ada lunch?"), Him);
        assert_eq!(to("[work] in #busy", "Grace: @ada.l, lunch?"), Him);
        assert_eq!(to("[work] in #busy", "Grace: @here lunch"), Him);
        assert_eq!(to("[work] in #busy", "Grace: @channel"), Him);
        assert_eq!(to("[work] in #busy", "Grace: @everyone, lunch"), Him);
    }

    #[test]
    fn a_longer_name_beginning_with_his_is_not_his() {
        assert_eq!(to("[work] in #busy", "Grace: @adam lunch?"), Batched);
        assert_eq!(to("[work] in #busy", "Grace: @ada.lovelace"), Batched);
        assert_eq!(to("[work] in #busy", "Grace: @hereford"), Batched);
    }

    #[test]
    fn any_other_channels_notice_naming_no_one_is_a_reply_in_a_thread_he_follows() {
        assert_eq!(to("[work] in #quiet", "Grace: done"), Followed);
        assert_eq!(to("[work] in quiet", "Grace: done"), Followed);
        // A longer name beginning with his names someone else.
        assert_eq!(to("[work] in #quiet", "Grace: @adam done"), Followed);
        assert_eq!(to("[work] in #quiet", "Grace: ada, here: done"), Followed);
        // A private channel is named without its #, and so is a group by
        // its title, which can't be told from one.
        assert_eq!(to("[work] in proj-delta", "Grace: done"), Followed);
        assert_eq!(to("[work] in Lunch Crew", "Grace: done"), Followed);
    }

    #[test]
    fn a_groups_direct_message_named_by_its_people_is_to_him() {
        let group = "[work] in Grace Hopper, Alan Kay";
        assert_eq!(to(group, "Grace: can you look now?"), Him);
        // One he set to every message is batched all the same.
        let ada = Addressed {
            names: vec!["ada".into()],
            every_message: vec!["Grace Hopper, Alan Kay".into()],
            ..Addressed::default()
        };
        assert_eq!(ada.to(group, "Grace: lunch?"), Batched);
        // Its daemon knows a group by other names, so it's asked of none.
        let asked = Addressed {
            posted: Some("daemons/chat.sock".into()),
            ..ada
        };
        assert_eq!(asked.asks(group, "Grace: lunch?"), None);
        // A list after a `#` is no group's people.
        assert_eq!(to("[work] in #a, b", "Grace: done"), Followed);
    }

    #[test]
    fn a_name_given_with_its_at_is_his_and_one_that_holds_nothing_is_none() {
        let named = |names: &[&str]| Addressed {
            names: names.iter().map(|name| (*name).to_owned()).collect(),
            ..Addressed::default()
        };
        let at = named(&["@ada"]);
        assert_eq!(at.to("[work] in #quiet", "Grace: @ada lunch?"), Him);
        assert_eq!(at.to("[work] in #quiet", "Grace: lunch?"), Followed);
        // An empty name would make every lone @ a mention, and count as
        // a name given, which is what tells a reply from one.
        let empty = named(&["", "ada"]);
        assert_eq!(
            empty.to("[work] in #quiet", "Grace: lunch @ noon"),
            Followed
        );
        let none = named(&["", " ", "@"]);
        assert_eq!(none.to("[work] in #quiet", "Grace: lunch?"), Him);
    }

    #[test]
    fn a_name_that_ends_a_sentence_is_still_his() {
        assert_eq!(to("[work] in #quiet", "Grace: thanks @ada."), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @ada... are you there"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @here. done"), Him);
        assert_eq!(to("[work] in #busy", "Grace: heads up @channel."), Him);
        assert_eq!(to("[work] in #quiet", "Grace: ask @ada_ instead"), Him);
        // A full stop with a letter after it goes on a longer name.
        assert_eq!(to("[work] in #quiet", "Grace: @ada.lovelace"), Followed);
        assert_eq!(to("[work] in #quiet", "Grace: @ada_l done"), Followed);
        assert_eq!(to("[work] in #quiet", "Grace: @ada.2 done"), Followed);
        // Every place his name may stand is read, not the first alone.
        assert_eq!(to("[work] in #quiet", "Grace: @adam and @ada, look"), Him);
    }

    #[test]
    fn any_other_channels_notice_naming_him_or_everyone_there_is_to_him() {
        assert_eq!(to("[work] in #quiet", "Grace: @ada done?"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: thanks @ada.l"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @here done"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @channel done"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @everyone done"), Him);
    }

    #[test]
    fn a_name_written_in_another_case_is_still_his() {
        assert_eq!(to("[work] in #quiet", "Grace: @Ada done?"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @ADA.L done?"), Him);
        assert_eq!(to("[work] in #busy", "Grace: @Here lunch"), Him);
        assert_eq!(to("[work] in #quiet", "Grace: @Adam done?"), Followed);
        // And so is one the machine gives in another case than it's written.
        let ada = Addressed {
            names: vec!["Ada Lovelace".into()],
            ..Addressed::default()
        };
        assert_eq!(ada.to("[work] in #quiet", "Grace: @ada lovelace?"), Him);
        assert_eq!(ada.to("[work] in #quiet", "Grace: @Ada Lovelace?"), Him);
    }

    #[test]
    fn a_shape_it_doesnt_know_is_to_him() {
        assert_eq!(to("Slack", "You have a new message"), Him);
        assert_eq!(to("[work] said something", "Grace: hi"), Him);
    }

    #[test]
    fn only_a_direct_messages_and_a_channels_notices_are_of_one_conversation() {
        assert!(conversation("[work] from Grace Hopper"), "a direct message");
        assert!(conversation("[work] in #random"), "a channel");
        for unknown in ["Slack", "[work] said something", "from Grace", ""] {
            assert!(!conversation(unknown), "{unknown:?} was of one");
        }
    }

    #[test]
    fn a_channels_notice_naming_no_one_is_asked_of_where_there_is_a_daemon_to_ask() {
        let ada = Addressed {
            names: vec!["ada".into()],
            bots: vec!["Merge Bot".into()],
            every_message: vec!["busy".into()],
            posted: Some("daemons/chat.sock".into()),
            ..Addressed::default()
        };
        let asked = ada.asks("[work] in #busy", "Grace: lunch: noon?");
        let wanted = Asked {
            socket: "daemons/chat.sock".into(),
            channel: "busy".into(),
            words: "lunch: noon?".into(),
        };
        assert_eq!(asked, Some(wanted), "a busy channel's, unasked");
        // One read as a reply in a thread he follows may be a post.
        let asked_of = |summary: &str| {
            let asked = ada.asks(summary, "Grace: lunch?");
            asked.map(|asked| (asked.channel, asked.words))
        };
        let quiet = Some(("quiet".to_owned(), "lunch?".to_owned()));
        assert_eq!(asked_of("[work] in #quiet"), quiet, "a quiet channel's");
        let private = Some(("proj-delta".to_owned(), "lunch?".to_owned()));
        assert_eq!(asked_of("[work] in proj-delta"), private, "a private one's");
        // Asked in plain words, as the channel's history holds them.
        let marked = ada.asks(
            "[work] in #quiet",
            "Grace: ci &amp; deploy are &lt;green&gt;",
        );
        let words = marked.map(|asked| asked.words);
        assert_eq!(
            words.as_deref(),
            Some("ci & deploy are <green>"),
            "its markup"
        );
        // One with no words is told from a post by its time alone, which
        // is too little to sound on, so it's asked of only where a post
        // is the quieter answer.
        for wordless in [
            "Grace: 👍",
            "Grace: ??",
            "Grace: @alan",
            "Grace: :shipit: :+1:",
        ] {
            assert_eq!(ada.asks("[work] in #quiet", wordless), None, "{wordless}");
            let busy = ada.asks("[work] in #busy", wordless);
            assert!(busy.is_some(), "{wordless} in a busy channel");
        }
        // A mention and a direct message, a person's, a group's or a
        // bot's, are known already.
        assert_eq!(ada.asks("[work] in #busy", "Grace: @ada lunch?"), None);
        assert_eq!(ada.asks("[work] in #quiet", "Grace: @ada lunch?"), None);
        assert_eq!(asked_of("[work] in Grace Hopper, Alan Kay"), None);
        assert_eq!(asked_of("[work] from Grace Hopper"), None);
        assert_eq!(ada.asks("[work] from Merge Bot", "merged"), None);
        let unasked = Addressed {
            posted: None,
            ..ada
        };
        assert_eq!(unasked.asks("[work] in #busy", "Grace: lunch?"), None);
        assert_eq!(unasked.asks("[work] in #quiet", "Grace: lunch?"), None);
    }

    #[test]
    fn a_post_he_was_told_of_in_a_quiet_channel_is_to_him_and_a_reply_stays_one() {
        let ada = Addressed {
            names: vec!["ada".into()],
            every_message: vec!["busy".into()],
            ..Addressed::default()
        };
        let told = |summary: &str, post| ada.told(summary, "Grace: the deploy is out", post);
        // Slack tells him of a post there only for a reason these words
        // don't show, as a group's handle or a name past where it cut.
        assert_eq!(told("[work] in #quiet", Some(true)), Him, "a post");
        assert_eq!(told("[work] in proj-delta", Some(true)), Him, "a private");
        assert_eq!(told("[work] in #quiet", Some(false)), Followed, "a reply");
        assert_eq!(told("[work] in #quiet", None), Followed, "no answer");
        // Where he reads every message, a post is one of the many.
        assert_eq!(told("[work] in #busy", Some(true)), Batched, "a busy post");
        assert_eq!(told("[work] in #busy", Some(false)), Followed, "its reply");
        assert_eq!(told("[work] in #busy", None), Followed, "its silence");
        // With no names given, no answer makes a channel's less his.
        let nameless = Addressed {
            every_message: vec!["busy".into()],
            ..Addressed::default()
        };
        let reply = nameless.told("[work] in #busy", "Grace: on it", Some(false));
        assert_eq!(reply, Him, "a nameless machine's reply");
    }

    #[test]
    fn with_nothing_given_only_a_bots_message_could_be_batched_and_none_is() {
        let none = Addressed::default();
        assert_eq!(none.to("[work] in #busy", "Grace: lunch?"), Him);
        assert_eq!(none.to("[work] from Merge Bot", "merged"), Him);
    }

    #[test]
    fn with_no_name_given_a_channels_notice_cant_be_told_a_reply_so_is_to_him() {
        let nameless = Addressed {
            every_message: vec!["busy".into()],
            ..Addressed::default()
        };
        assert_eq!(nameless.to("[work] in #quiet", "Grace: done"), Him);
        assert_eq!(nameless.to("[work] in #busy", "Grace: lunch?"), Batched);
    }
}
