//! The programs that write to Joel directly in Slack, by the names its
//! notices give them, so the notices daemon counts their direct
//! messages with no sound and no machine types who they are (Joel,
//! 2026-12-15, asked why channel names were typed into a list at all,
//! and the bots were the last list typed). A notice says who a direct
//! message is from by name alone, so a bot is known ahead or not at
//! all. The rounds learn each as they name the direct message it's in,
//! from the `users.info` they ask already, which says `is_bot`;
//! `addressed` says those of the workspace signed in to; and they're
//! kept in a file through a restart, since the rounds take minutes to
//! name every conversation again and a bot's message would knock until
//! they had. Read on 2026-12-16: of Joel's 85 direct messages 14 were
//! a bot's, each with a real name and none with a name it shows, and
//! each of the three a machine typed was one of them by that name.
//!
//! Known wrong: a bot's message before a round first names it knocks;
//! one renamed is learned by its new name only once the daemon starts
//! again, since a conversation is named once a run; and none is ever
//! forgotten, so a person who takes a bot's exact name is counted as
//! it was.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use crate::Refused;
use crate::unreads::{Name, answered};

/// Slack's own bot, which `users.info` doesn't say is one.
const SLACKBOT: &str = "USLACKBOT";

/// Whose a direct message is, from `users.info`: their name in Slack,
/// none where Slack gives none, and whether they're a bot, as `is_bot`
/// says or as Slack's own is.
pub(crate) fn whose(said: &Value) -> Result<Name, Refused> {
    answered(said)?;
    let profile = |key: &str| {
        said.pointer(&format!("/user/{key}"))
            .and_then(Value::as_str)
            .filter(|name| !name.is_empty())
    };
    let name = profile("profile/real_name")
        .or_else(|| profile("real_name"))
        .or_else(|| profile("name"))
        .unwrap_or_default()
        .to_owned();
    let marked = said.pointer("/user/is_bot").and_then(Value::as_bool) == Some(true);
    let bot = marked || profile("id") == Some(SLACKBOT);
    Ok(Name { name, bot })
}

/// The bots known, shared by the rounds that learn them and the asks
/// that say them.
#[derive(Clone, Default)]
pub struct Bots(Arc<Mutex<Known>>);

#[derive(Default)]
struct Known {
    /// Each workspace's, by its id.
    names: BTreeMap<String, BTreeSet<String>>,
    /// Whether any was learned since they were last given to keep.
    unkept: bool,
}

impl Bots {
    fn lock(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes those an earlier run kept, as `unkept` gave them, beside
    /// any learned since.
    ///
    /// # Errors
    ///
    /// Where `kept` isn't what `unkept` gives, when none of it is taken.
    pub fn take(&self, kept: &str) -> Result<(), serde_json::Error> {
        let names: BTreeMap<String, BTreeSet<String>> = serde_json::from_str(kept)?;
        let mut known = self.lock();
        for (team, bots) in names {
            known.names.entry(team).or_default().extend(bots);
        }
        Ok(())
    }

    /// Learns that who the direct message named `name` is with, in the
    /// workspace `team`, is a bot.
    pub fn learn(&self, team: &str, name: &str) {
        let mut known = self.lock();
        let names = known.names.entry(team.to_owned()).or_default();
        if names.insert(name.to_owned()) {
            known.unkept = true;
        }
    }

    /// The bots of the workspace `team`, in order.
    #[must_use]
    pub fn of(&self, team: &str) -> Vec<String> {
        let known = self.lock();
        let names = known.names.get(team);
        names.into_iter().flatten().cloned().collect()
    }

    /// Them all, as text to keep, where any was learned since this last
    /// gave them, and none where none was.
    #[must_use]
    pub fn unkept(&self) -> Option<String> {
        let mut known = self.lock();
        std::mem::take(&mut known.unkept).then(|| json!(known.names).to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bot_is_known_in_the_workspace_it_was_learned_in_and_kept_once() {
        let bots = Bots::default();
        assert_eq!(bots.unkept(), None, "none learned, yet some to keep");
        bots.learn("T1", "Merge Bot");
        bots.learn("T1", "Deploys");
        bots.learn("T2", "Pager");
        assert_eq!(bots.of("T1"), ["Deploys", "Merge Bot"]);
        assert_eq!(bots.of("T2"), ["Pager"]);
        assert_eq!(bots.of("T3"), Vec::<String>::new());
        let kept = bots.unkept().expect("some were learned");
        assert_eq!(bots.unkept(), None, "given to keep twice");
        // One known already is nothing new to keep; another is.
        bots.learn("T1", "Deploys");
        assert_eq!(bots.unkept(), None, "one known was kept again");
        bots.learn("T1", "Standup");
        assert!(bots.unkept().is_some(), "a new one wasn't kept");
        // What was kept is taken by the next run, beside what it learns.
        let next = Bots::default();
        next.learn("T1", "Standup");
        next.take(&kept).expect("it reads what was kept");
        assert_eq!(next.of("T1"), ["Deploys", "Merge Bot", "Standup"]);
        assert_eq!(next.of("T2"), ["Pager"]);
    }

    #[test]
    fn whose_a_direct_message_is_says_their_name_and_whether_theyre_a_bot() {
        let user = |user: Value| whose(&json!({"ok": true, "user": user}));
        let named = |name: &str, bot: bool| {
            Ok(Name {
                name: name.to_owned(),
                bot,
            })
        };
        let ada = json!({"id": "U7", "name": "ada", "is_bot": false,
            "profile": {"real_name": "Ada L", "display_name": "ada"}});
        assert_eq!(user(ada), named("Ada L", false), "a person");
        // A bot shows no name of its own choosing, only its real one.
        let deploys = json!({"id": "U8", "name": "deploys", "real_name": "Deploys",
            "is_bot": true, "profile": {"real_name": "Deploys", "display_name": ""}});
        assert_eq!(user(deploys), named("Deploys", true), "a bot");
        let slackbot = json!({"id": "USLACKBOT", "name": "slackbot", "is_bot": false,
            "profile": {"real_name": "Slackbot"}});
        assert_eq!(user(slackbot), named("Slackbot", true), "Slack's own");
        // One Slack doesn't mark is a person, whatever else it says.
        let unmarked = json!({"id": "U9", "name": "grace", "is_app_user": true});
        assert_eq!(user(unmarked), named("grace", false), "one not marked");
        let refused = whose(&json!({"ok": false, "error": "user_not_found"}));
        assert!(refused.is_err(), "a refusal named someone: {refused:?}");
    }

    #[test]
    fn what_wasnt_kept_by_this_is_refused_whole() {
        let bots = Bots::default();
        bots.learn("T1", "Deploys");
        for odd in ["", "[]", r#"{"T1": "Pager"}"#, r#"{"T1": ["Pager", 7]}"#] {
            assert!(bots.take(odd).is_err(), "{odd:?} was taken");
        }
        assert_eq!(bots.of("T1"), ["Deploys"]);
    }
}
