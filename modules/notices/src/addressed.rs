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
//! channel notices and at most 5 of them named him. The names, bots and
//! channels are the machine's to give, since core names no one. Inside
//! the channels he set to every message, a post and a reply in a thread
//! he follows read alike, so where the sender's daemon can say which
//! from the channel's history (`posted`), it's asked, and a reply stands
//! as any other thread's (2026-11-12: 36 such replies went silent).
//!
//! A group's direct message comes worded as a channel's, "in" its people
//! or its title, with no `#`, as a private channel's does. One named by
//! its people, a list, is known for a group's, and is to him as one
//! person's is.
//!
//! Known wrong, each reading as a thread's reply and making no sound: a
//! mention by a group's handle that isn't among his names; a mention
//! past where Slack cut a long notice's words short; and a direct
//! message in a group that has a title, which can't be told from a
//! private channel's notice.

use serde::Deserialize;

/// What's to Joel, for one sender, as the machine gives it.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Addressed {
    /// The names he's mentioned by, without the `@`, as his display name
    /// and his handle: a mention reads as one of them.
    pub names: Vec<String>,
    /// Those whose direct messages are a program's, not a person's.
    pub bots: Vec<String>,
    /// The channels he set to tell him every message, without the `#`.
    pub every_message: Vec<String>,
    /// The socket of the sender's daemon that says whether one of those
    /// channels' notices was a post, from the runtime folder where it
    /// isn't absolute, as `daemons/slack-unreads.sock`; none to ask none.
    pub posted: Option<String>,
}

/// What's asked of the sender's daemon of a notice batched from a channel
/// he reads every message of: whether it was a post there.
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
        let Some((_, said)) = summary
            .strip_prefix('[')
            .and_then(|rest| rest.split_once("] "))
        else {
            return To::Him;
        };
        if let Some(from) = said.strip_prefix("from ") {
            return if self.bots.iter().any(|bot| bot == from) {
                To::Batched
            } else {
                To::Him
            };
        }
        let Some(place) = said.strip_prefix("in ") else {
            return To::Him;
        };
        let channel = place.trim_start_matches('#');
        // No channel's name holds a comma, so a list with no `#` is the
        // people of a group's direct message.
        let group = !place.starts_with('#') && place.contains(", ");
        if self.mentions(body) {
            To::Him
        } else if self.every_message.iter().any(|every| every == channel) {
            To::Batched
        } else if group {
            To::Him
        } else {
            self.replied()
        }
    }

    /// How a channel's notice that is a reply in a thread he follows
    /// stands, as one from a channel he reads every message of does once
    /// its sender's daemon said it wasn't a post: his to read with no
    /// sound, or to him where the machine gives none of his names, since
    /// a mention can't then be told from such a reply.
    pub fn replied(&self) -> To {
        if self.names.is_empty() {
            To::Him
        } else {
            To::Followed
        }
    }

    /// What to ask of a notice `to` batches from a channel he reads every
    /// message of, where there's a daemon to ask; none for any other.
    pub fn asks(&self, summary: &str, body: &str) -> Option<Asked> {
        let socket = self.posted.clone()?;
        let (_, said) = summary.strip_prefix('[')?.split_once("] ")?;
        let channel = said.strip_prefix("in ")?.trim_start_matches('#');
        if self.to(summary, body) != To::Batched {
            return None;
        }
        let words = body.split_once(": ").map_or(body, |(_, words)| words);
        Some(Asked {
            socket,
            channel: channel.to_owned(),
            words: words.to_owned(),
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
        self.names.iter().any(|name| named(name)) || EVERYONE.into_iter().any(named)
    }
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
            posted: None,
        };
        ada.to(summary, body)
    }

    #[test]
    fn a_persons_direct_message_is_to_him_and_a_bots_is_batched() {
        assert_eq!(to("[work] from Grace Hopper", "hi"), Him);
        assert_eq!(to("[work] from Merge Bot", "merged"), Batched);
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
    fn a_busy_channels_notice_is_asked_of_where_there_is_a_daemon_to_ask() {
        let ada = Addressed {
            names: vec!["ada".into()],
            bots: vec!["Merge Bot".into()],
            every_message: vec!["busy".into()],
            posted: Some("daemons/chat.sock".into()),
        };
        let asked = ada.asks("[work] in #busy", "Grace: lunch: noon?");
        let wanted = Asked {
            socket: "daemons/chat.sock".into(),
            channel: "busy".into(),
            words: "lunch: noon?".into(),
        };
        assert_eq!(asked, Some(wanted), "a busy channel's, unasked");
        // A mention, another channel and a bot's message are known already.
        assert_eq!(ada.asks("[work] in #busy", "Grace: @ada lunch?"), None);
        assert_eq!(ada.asks("[work] in #quiet", "Grace: lunch?"), None);
        assert_eq!(ada.asks("[work] from Merge Bot", "merged"), None);
        let unasked = Addressed {
            posted: None,
            ..ada
        };
        assert_eq!(unasked.asks("[work] in #busy", "Grace: lunch?"), None);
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
