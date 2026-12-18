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
//! them. No machine gives any of the three: the read held a day with
//! no reading failed, and the channels typed shared none with those he
//! had set so. What the daemon last said is kept through a restart
//! (store.rs); until it first says on a machine, nothing is known of
//! him, so every notice of a known shape is to him. Inside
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
//! Two more come with no workspace, each titled in Slack's own fixed
//! words (2026-12-17: 5 of 675 kept were so, read by their titles
//! alone): "Reminder due", for a reminder set for him that has come
//! due, and "<person> mentioned you – #<channel>", where Slack itself
//! says he was named. Both are to him, and neither is of a
//! conversation that knocks once (daemon.rs): two reminders are
//! unrelated, and the shell can't tell a mention so titled read in
//! Slack, so its next would lie silent after he'd answered the first.
//! Any other shape is one this doesn't know, which is to him too, and
//! is said in the journal by its notice's id (daemon.rs), so the next
//! kind Slack sends is found there.
//!
//! Known wrong, each reading as a thread's reply and making no sound: a
//! mention by a group's handle, which no machine can name for him, or
//! by a name he goes by in a workspace the daemon isn't signed in to,
//! or one past
//! where Slack cut a long notice's words short, inside a thread's reply
//! the daemon doesn't find, as one in a thread begun further back than
//! it reads; a post or a reply that names him so
//! with no other word, which isn't asked of, or whose notice words a
//! name otherwise than the channel's history holds it, as one of two
//! words; and a direct message in a group that has a title, which
//! can't be told from a private channel's notice, and which the
//! sender's daemon knows by its people. And one that sounds wrongly: the ask names a channel
//! with no workspace, so where two workspaces hold a channel of one
//! name, the daemon's one may answer for the other's. And one quieter
//! for a loud start: a channel's plain notice before the first reading
//! knocks, and so spends the conversation's one knock (daemon.rs), and
//! a mention there makes none while that lies unread.

use serde::{Deserialize, Serialize};

/// What's to Joel, for one sender: where the machine says to ask, and
/// what was last read there.
#[derive(Debug, Default, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Addressed {
    /// The socket of the sender's daemon that says whether a channel's
    /// notice was a post, from the runtime folder where it isn't
    /// absolute, as `daemons/slack-unreads.sock`; none to ask none.
    pub posted: Option<String>,
    /// What that daemon last said he set in the program itself, kept
    /// through a restart: nothing until it first has.
    #[serde(skip)]
    pub set: Set,
}

/// What Joel set in a chat program itself, as its daemon reads it there
/// and answers `addressed` with, and as the last one is kept through a
/// restart (store.rs).
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Set {
    /// The names he's mentioned by, as his display name and his handle:
    /// a mention reads as one of them. One said with its `@` is read
    /// without it, and one that holds nothing is none.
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
    /// Whether the daemon is still naming his conversations since it
    /// started, so `bots` may be short of one it said before: those
    /// stand until it says it's done (daemon.rs's `State::set`). One
    /// that doesn't say is taken as done.
    pub learning: bool,
    /// Those the daemon knows as a bot and says as none, since a
    /// person he has a direct message with goes by the name: one it
    /// said a bot before doesn't stand through its learning.
    pub not_bots: Vec<String>,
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
    /// channel's where none of his names was read, since a
    /// mention can't then be told from a thread's reply, and so is one
    /// from a group named by its people, which is a direct message.
    pub fn to(&self, summary: &str, body: &str) -> To {
        let place = match shape(summary) {
            Shape::Direct if self.from_a_bot(summary) => return To::Batched,
            // A reminder of his and Slack's own word that he was named
            // are to him as one person's message is.
            Shape::Direct | Shape::Reminder | Shape::Mention | Shape::Unknown => return To::Him,
            Shape::In(place) => place,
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

    /// His names as a mention holds them, those he goes by in the
    /// program itself, each without an `@` it was said with, and none
    /// that holds nothing: an empty one would make every lone `@` a
    /// mention, and one that can match nothing would still count as a
    /// name read.
    fn names(&self) -> impl Iterator<Item = &str> {
        self.set
            .names
            .iter()
            .map(|name| name.trim().trim_start_matches('@'))
            .filter(|name| !name.is_empty())
    }

    /// Whether a place tells him every message: a channel he set so in
    /// the program itself, which where a channel he set nothing for
    /// tells him all is any but those he set to less. A group's direct
    /// message named by its people is no channel he set nothing for:
    /// the program's daemon names it in neither list, and it's to him.
    fn every(&self, place: &str) -> bool {
        let channel = place.trim_start_matches('#');
        let among = |channels: &[String]| channels.iter().any(|one| one == channel);
        if self.set.every_unset {
            !people(place) && !among(&self.set.not_every)
        } else {
            among(&self.set.every_message)
        }
    }

    /// How a channel's notice that is a reply in a thread he follows
    /// stands, as one from a channel he reads every message of does once
    /// its sender's daemon said it wasn't a post: his to read with no
    /// sound, or to him where none of his names was read, since
    /// a mention can't then be told from such a reply.
    pub fn replied(&self) -> To {
        if self.names().next().is_none() {
            To::Him
        } else {
            To::Followed
        }
    }

    /// Whether a notice is a direct message from a bot the program's
    /// daemon learned, by its sender's name whole and as written.
    pub fn from_a_bot(&self, summary: &str) -> bool {
        let said = summary.strip_prefix('[');
        let said = said.and_then(|rest| rest.split_once("] "));
        let from = said.and_then(|(_, said)| said.strip_prefix("from "));
        from.is_some_and(|from| self.set.bots.iter().any(|bot| bot == from))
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
    /// case: a name he goes by in one case and Slack writes in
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

/// What a notice's summary says after its workspace, or none for one
/// that names no workspace.
fn said(summary: &str) -> Option<&str> {
    let rest = summary.strip_prefix('[')?;
    rest.split_once("] ").map(|(_, said)| said)
}

/// Slack's own title, whole, for a reminder set for Joel that came due.
const REMINDER: &str = "Reminder due";

/// Slack's own words between who named Joel and the channel they named
/// him in, where it says so itself: an en dash, with a space each side.
const MENTIONED: &str = " mentioned you \u{2013} #";

/// What a chat program's notice is by its summary alone, as Slack's
/// desktop app words each: its fixed words are its format, read here
/// as such, and no person's or channel's name is.
#[derive(Debug, PartialEq, Eq)]
enum Shape<'a> {
    /// "[<workspace>] from <person>".
    Direct,
    /// "[<workspace>] in <place>", with the place.
    In(&'a str),
    /// "Reminder due".
    Reminder,
    /// "<person> mentioned you – #<channel>", whole: a channel's name
    /// holds no space, so one with more after it is not this.
    Mention,
    /// Any other.
    Unknown,
}

fn shape(summary: &str) -> Shape<'_> {
    if let Some(said) = said(summary) {
        return match said.strip_prefix("in ") {
            Some(place) => Shape::In(place),
            None if said.starts_with("from ") => Shape::Direct,
            None => Shape::Unknown,
        };
    }
    if summary == REMINDER {
        return Shape::Reminder;
    }
    let named = |(who, channel): (&str, &str)| {
        !who.is_empty() && !channel.is_empty() && !channel.contains(char::is_whitespace)
    };
    if summary.split_once(MENTIONED).is_some_and(named) {
        Shape::Mention
    } else {
        Shape::Unknown
    }
}

/// Whether a summary is a direct message's or a channel's, so the
/// notices that share it are of one conversation, which knocks once
/// while it lies unread: two reminders under their one title are
/// unrelated, two in a shape this doesn't know may be, and a mention
/// Slack says itself is one the shell can't tell read in Slack, so each
/// of those knocks.
pub fn conversation(summary: &str) -> bool {
    matches!(shape(summary), Shape::Direct | Shape::In(_))
}

/// Whether a summary is in no shape this knows.
pub fn unknown(summary: &str) -> bool {
    shape(summary) == Shape::Unknown
}

/// Whether a place a notice says it's "in" is the people of a group's
/// direct message: no channel's name holds a comma, so a list with no
/// `#` before it is one.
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

    /// One who goes by these names in the program, set these channels
    /// there to tell every message, and is written to by one bot.
    fn who(names: &[&str], every: &[&str]) -> Addressed {
        let owned = |all: &[&str]| -> Vec<String> { all.iter().map(|one| (*one).into()).collect() };
        Addressed {
            set: Set {
                names: owned(names),
                every_message: owned(every),
                bots: vec!["Merge Bot".into()],
                ..Set::default()
            },
            ..Addressed::default()
        }
    }

    /// How a notice stands to Ada, who set two channels to tell her every
    /// message.
    fn to(summary: &str, body: &str) -> To {
        who(&["ada", "ada.l"], &["busy", "team chat"]).to(summary, body)
    }

    /// One who set this in the program, as its daemon says it.
    fn set(said: &str) -> Addressed {
        Addressed {
            set: serde_json::from_str(said).expect("it reads"),
            ..Addressed::default()
        }
    }

    #[test]
    fn what_he_set_in_the_program_itself_is_what_its_notices_are_judged_by() {
        let ada = set(r#"{"names": ["Ada L"], "everyMessage": ["busy"]}"#);
        assert_eq!(ada.to("[work] in #busy", "Grace: lunch?"), Batched);
        assert_eq!(ada.to("[work] in #busy", "Grace: @Ada L lunch?"), Him);
        // A name read makes a reply tellable from a mention.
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
    fn what_a_machine_still_gives_of_him_is_held_to_by_nothing() {
        let typed = r#"{"names": ["ada"], "bots": ["Merge Bot"], "everyMessage": ["busy"]}"#;
        let ada: Addressed = serde_json::from_str(typed).expect("it reads");
        assert_eq!(ada.to("[work] in #busy", "Grace: lunch?"), Him);
        assert_eq!(ada.to("[work] from Merge Bot", "merged"), Him);
    }

    #[test]
    fn a_persons_direct_message_is_to_him_and_a_bots_is_batched() {
        assert_eq!(to("[work] from Grace Hopper", "hi"), Him);
        assert_eq!(to("[work] from Merge Bot", "merged"), Batched);
    }

    #[test]
    fn a_bot_the_programs_daemon_learned_is_batched_by_its_name_whole_as_written() {
        let learned = set(r#"{"bots": ["Deploys"]}"#);
        assert_eq!(learned.to("[work] from Deploys", "shipped"), Batched);
        assert_eq!(learned.to("[work] from Merge Bot", "merged"), Him);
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
        let ada = who(&["ada"], &["Grace Hopper, Alan Kay"]);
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
    fn a_name_said_with_its_at_is_his_and_one_that_holds_nothing_is_none() {
        let named = |names: &[&str]| who(names, &[]);
        let at = named(&["@ada"]);
        assert_eq!(at.to("[work] in #quiet", "Grace: @ada lunch?"), Him);
        assert_eq!(at.to("[work] in #quiet", "Grace: lunch?"), Followed);
        // An empty name would make every lone @ a mention, and count as
        // a name read, which is what tells a reply from one.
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
        // And so is one he goes by in another case than it's written.
        let ada = who(&["Ada Lovelace"], &[]);
        assert_eq!(ada.to("[work] in #quiet", "Grace: @ada lovelace?"), Him);
        assert_eq!(ada.to("[work] in #quiet", "Grace: @Ada Lovelace?"), Him);
    }

    /// A mention as Slack titles it itself, with its en dash.
    const NAMED: &str = "Grace Hopper mentioned you \u{2013} #random";

    #[test]
    fn a_shape_it_doesnt_know_is_to_him() {
        assert_eq!(to("Slack", "You have a new message"), Him);
        assert_eq!(to("[work] said something", "Grace: hi"), Him);
    }

    #[test]
    fn a_reminder_due_and_a_mention_slack_says_itself_are_known_and_to_him() {
        // Neither names him in its words, and neither needs to.
        assert_eq!(to("Reminder due", "Grace Hopper: ship it"), Him);
        assert_eq!(to(NAMED, "are you about?"), Him);
        for known in [
            "Reminder due",
            NAMED,
            "[work] from Grace Hopper",
            "[work] in #random",
        ] {
            assert!(!unknown(known), "{known:?} wasn't known");
        }
        // Slack's words are read whole and as it writes them: a hyphen
        // for its dash, no one before them, no channel after, a
        // workspace before, or a reminder's title in other words is a
        // shape not known.
        for other in [
            "Slack",
            "",
            "[work] said something",
            "from Grace",
            "Reminder",
            "reminder due",
            "Reminder due soon",
            "Grace Hopper mentioned you - #random",
            "Grace Hopper mentioned you \u{2013} random",
            " mentioned you \u{2013} #random",
            "Grace Hopper mentioned you \u{2013} #",
            "Grace Hopper mentioned you \u{2013} #random and more",
            "[work] Grace Hopper mentioned you \u{2013} #random",
        ] {
            assert!(unknown(other), "{other:?} was known");
        }
    }

    #[test]
    fn only_a_direct_messages_and_a_channels_notices_are_of_one_conversation() {
        assert!(conversation("[work] from Grace Hopper"), "a direct message");
        assert!(conversation("[work] in #random"), "a channel");
        // Two reminders are unrelated, two not known may be, and a
        // mention so titled is never told read in Slack.
        for apart in [
            "Reminder due",
            NAMED,
            "Slack",
            "[work] said something",
            "from Grace",
            "",
        ] {
            assert!(!conversation(apart), "{apart:?} was of one");
        }
    }

    #[test]
    fn a_channels_notice_naming_no_one_is_asked_of_where_there_is_a_daemon_to_ask() {
        let ada = Addressed {
            posted: Some("daemons/chat.sock".into()),
            ..who(&["ada"], &["busy"])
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
        let ada = who(&["ada"], &["busy"]);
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
        // With no name known, no answer makes a channel's less his. A
        // reading with none of his names is refused (posted.rs), so
        // this is one whose names hold nothing.
        let nameless = who(&["@"], &["busy"]);
        let reply = nameless.told("[work] in #busy", "Grace: on it", Some(false));
        assert_eq!(reply, Him, "a reply to one no name was read of");
    }

    #[test]
    fn with_nothing_read_yet_every_notice_of_a_known_shape_is_to_him() {
        let none = Addressed::default();
        assert_eq!(none.to("[work] in #busy", "Grace: lunch?"), Him);
        assert_eq!(none.to("[work] from Merge Bot", "merged"), Him);
    }

    #[test]
    fn with_only_a_name_that_holds_nothing_read_a_channels_notice_is_to_him() {
        let nameless = who(&["@"], &["busy"]);
        assert_eq!(nameless.to("[work] in #quiet", "Grace: done"), Him);
        assert_eq!(nameless.to("[work] in #busy", "Grace: lunch?"), Batched);
    }
}
