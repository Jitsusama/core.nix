//! What Joel set in Slack itself, read so no machine types it: which
//! conversations tell him every message, and the names a mention of him
//! reads as (Joel, 2026-12-15, asked why channel names were typed into
//! a list at all). The notices daemon asks for these (daemon.rs's
//! `addressed`) to tell a post that's one of the many from one that
//! names him.
//!
//! Slack keeps his notification settings as one string of JSON in his
//! preferences, `all_notifications_prefs`, read with `users.prefs.get`:
//! under `global`, what a channel tells him of where he set nothing for
//! it (`global_desktop`), and under `channels`, by a conversation's id,
//! what he set for that one (`desktop`) and whether he muted it. Only
//! what a setting is and which conversation it's for is read; nothing of
//! it is kept past the answer, and no message's words are read at all.
//!
//! The groups he's in are read too, by their ids alone, from
//! `usergroups.list`: a post that mentions one names him, and Slack
//! hands some sign-ins no group's handle, so a mention is told by the
//! group's id in the post's own text (posted.rs's `names`).

use std::collections::BTreeMap;

use serde_json::Value;

use crate::Refused;
use crate::unreads::answered;

/// What a conversation set to tell him every message is set to.
const EVERYTHING: &str = "everything";

/// Which conversations tell Joel every message.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Every {
    /// Whether a channel he set nothing for tells him every message.
    pub unset: bool,
    /// Whether each conversation he did set tells him every message, by
    /// its id. One he muted isn't among them, whatever else it's set
    /// to: it tells him of nothing, so there's nothing of its to judge,
    /// and he mutes many more than he sets.
    set: BTreeMap<String, bool>,
}

impl Every {
    /// The ids of the channels set as `every` says, in their order: a
    /// direct message, whose id begins with a `D`, is no channel.
    pub fn channels(&self, every: bool) -> impl Iterator<Item = &str> {
        self.set
            .iter()
            .filter(move |(id, told)| **told == every && !id.starts_with('D'))
            .map(|(id, _)| id.as_str())
    }
}

/// Which conversations tell him every message, from Slack's answer to
/// `users.prefs.get`.
///
/// # Errors
///
/// Slack's refusal, and what it answered where that holds no settings
/// that read, since settings not read are no settings to judge by.
pub fn every(said: &Value) -> Result<Every, Refused> {
    let unread = || Refused::Unreachable("Slack's preferences hold no settings that read".into());
    let kept = answered(said)?
        .pointer("/prefs/all_notifications_prefs")
        .and_then(Value::as_str)
        .ok_or_else(unread)?;
    let kept: Value = serde_json::from_str(kept).map_err(|_| unread())?;
    let desktop = |of: &Value| of.get("desktop").and_then(Value::as_str) == Some(EVERYTHING);
    let unset = kept
        .pointer("/global/global_desktop")
        .and_then(Value::as_str);
    let channels = kept.get("channels").and_then(Value::as_object);
    let (Some(unset), Some(channels)) = (unset, channels) else {
        return Err(unread());
    };
    let set = channels
        .iter()
        .filter_map(|(id, of)| {
            let muted = of.get("muted").and_then(Value::as_bool) == Some(true);
            let set = !muted && of.get("desktop").is_some();
            set.then(|| (id.clone(), desktop(of)))
        })
        .collect();
    Ok(Every {
        unset: unset == EVERYTHING,
        set,
    })
}

/// The names a mention of him reads as, from Slack's answer to
/// `users.info` for his own id: the name he shows, his handle and his
/// whole name, each once.
///
/// # Errors
///
/// Slack's refusal.
pub fn names(said: &Value) -> Result<Vec<String>, Refused> {
    let user = answered(said)?;
    let mut names: Vec<String> = Vec::new();
    for held in [
        "/user/profile/display_name",
        "/user/name",
        "/user/real_name",
    ] {
        let name = user
            .pointer(held)
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        if !name.is_empty() && !names.iter().any(|known| known == name) {
            names.push(name.to_owned());
        }
    }
    Ok(names)
}

/// The ids of the groups `me` is in, from Slack's answer to
/// `usergroups.list` asked with each group's people; one since deleted
/// is none he's in.
///
/// # Errors
///
/// Slack's refusal, and an answer that lists no groups at all.
pub fn groups(said: &Value, me: &str) -> Result<Vec<String>, Refused> {
    let listed = answered(said)?
        .get("usergroups")
        .and_then(Value::as_array)
        .ok_or_else(|| Refused::Unreachable("Slack listed no groups".into()))?;
    let his = listed.iter().filter(|group| {
        let gone = group.get("date_delete").and_then(Value::as_u64) > Some(0);
        let people = group.get("users").and_then(Value::as_array);
        !gone && people.is_some_and(|people| people.iter().any(|one| one == me))
    });
    let id = |group: &Value| group.get("id").and_then(Value::as_str).map(str::to_owned);
    Ok(his.filter_map(id).collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn the_groups_he_is_in_are_said_by_their_ids_and_one_deleted_is_none() {
        let said = json!({"ok": true, "usergroups": [
            {"id": "S1", "handle": "", "date_delete": 0, "users": ["U9", "U1"]},
            {"id": "S2", "date_delete": 0, "users": ["U9"]},
            {"id": "S3", "date_delete": 1_700_000_000, "users": ["U1"]},
            {"id": "S4", "users": ["U1"]},
            {"id": "S5"},
        ]});
        assert_eq!(groups(&said, "U1").expect("it reads"), ["S1", "S4"]);
        let none = json!({"ok": true, "usergroups": []});
        assert_eq!(groups(&none, "U1").expect("it reads"), Vec::<String>::new());
        assert!(groups(&json!({"ok": true}), "U1").is_err(), "none listed");
        let refused = json!({"ok": false, "error": "missing_scope"});
        assert!(groups(&refused, "U1").is_err(), "a refusal read as none");
    }

    /// Slack's answer holding `kept` as his notification settings.
    fn prefs(kept: &Value) -> Value {
        json!({"ok": true, "prefs": {"all_notifications_prefs": kept.to_string()}})
    }

    fn kept(unset: &str) -> Value {
        json!({
            "global": {"global_desktop": unset, "global_mpdm_desktop": "everything"},
            "channels": {
                "C1": {"desktop": "everything", "muted": false},
                "C2": {"desktop": "mentions_dms"},
                "C3": {"desktop": "everything", "muted": true},
                "C4": {"muted": false, "mobile": "everything"},
                "C5": {"desktop": "nothing"},
                "D6": {"desktop": "everything"},
                "G7": {"desktop": "everything"},
            },
        })
    }

    #[test]
    fn a_channel_set_to_everything_and_not_muted_tells_him_every_message() {
        let every = every(&prefs(&kept("mentions_dms"))).expect("it reads");
        assert!(!every.unset, "one he set nothing for told him all");
        let told: Vec<_> = every.channels(true).collect();
        assert_eq!(told, ["C1", "G7"], "a muted one, or a person's, was told");
        // One with nothing set for the desktop is as any he set nothing
        // for, and is neither; nor is one he muted.
        let untold: Vec<_> = every.channels(false).collect();
        assert_eq!(untold, ["C2", "C5"]);
    }

    #[test]
    fn what_he_set_for_all_channels_is_said_for_one_he_set_nothing_for() {
        let every = every(&prefs(&kept("everything"))).expect("it reads");
        assert!(every.unset, "one he set nothing for told him none");
    }

    #[test]
    fn settings_that_dont_read_are_refused_and_never_read_as_none_set() {
        let refused = |said: &Value| matches!(every(said), Err(Refused::Unreachable(_)));
        assert!(refused(&json!({"ok": true, "prefs": {}})), "none held");
        let garbled = json!({"ok": true, "prefs": {"all_notifications_prefs": "{"}});
        assert!(refused(&garbled), "a string that isn't JSON");
        assert!(refused(&prefs(&json!({"channels": {}}))), "no global");
        assert!(refused(&prefs(&json!({"global": {}}))), "no channels");
        assert!(refused(&json!({"ok": false, "error": "fatal_error"})));
        let signed_out = json!({"ok": false, "error": "invalid_auth"});
        assert!(matches!(every(&signed_out), Err(Refused::SignedOut)));
    }

    #[test]
    fn his_names_are_the_one_he_shows_his_handle_and_his_whole_name_each_once() {
        let user = |shown: &str| {
            json!({"ok": true, "user": {
                "name": "ada", "real_name": "Ada Lovelace",
                "profile": {"display_name": shown, "real_name": "Ada Lovelace"},
            }})
        };
        let named = names(&user("Ada L")).expect("it reads");
        assert_eq!(named, ["Ada L", "ada", "Ada Lovelace"]);
        let same = names(&user("ada")).expect("it reads");
        assert_eq!(same, ["ada", "Ada Lovelace"], "one said twice");
        let unshown = names(&user(" ")).expect("it reads");
        assert_eq!(unshown, ["ada", "Ada Lovelace"], "an empty one");
        let refused = json!({"ok": false, "error": "user_not_found"});
        assert!(names(&refused).is_err(), "a refusal read as no names");
    }

    #[test]
    fn a_conversation_slack_says_is_gone_is_told_from_any_other_refusal() {
        let gone = json!({"ok": false, "error": "channel_not_found"});
        let said = answered(&gone).expect_err("a refusal");
        assert!(matches!(said, Refused::Unreachable(why) if why == crate::unreads::GONE));
    }
}
