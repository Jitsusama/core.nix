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
//! what a setting is and which conversation it's for is read, and no
//! message's words are read at all. What was last read is kept in
//! memory, for as long as the daemon runs with the same sign-in, and
//! written nowhere.
//!
//! How Slack has them set is said in the journal too, by a
//! conversation's id and in Slack's own words for a setting: a day of
//! what this read against the channels a machine had typed as telling
//! him every message shared none of them, and nothing at hand said
//! whether Slack holds those under a word or a setting this doesn't
//! read, or doesn't hold them so at all. Only a setting's name is
//! said, and what it's set to only for the few named here that say
//! how loud it is (`LOUD`), since any other may hold words he wrote,
//! as his keywords are. What a line leaves out it counts.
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

/// What a conversation set to tell him less than every message is set
/// to: only what names him, or nothing.
const LESS: [&str; 2] = ["mentions_dms", "nothing"];

/// The settings whose values the journal may hold, each one of a few
/// words of Slack's or a yes or no: how loud a conversation is on a
/// desktop and a phone and whether it's muted, and how loud one he set
/// nothing for is. Any other is said by its name alone.
const LOUD: [&str; 7] = [
    "desktop",
    "mobile",
    "muted",
    "global_desktop",
    "global_mobile",
    "global_mpdm_desktop",
    "global_mpdm_mobile",
];

/// How many settings' names one line of the journal holds at most.
const NAMES: usize = 16;

/// Which conversations tell Joel every message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Every {
    /// Whether a channel he set nothing for tells him every message.
    pub unset: bool,
    /// Whether each conversation he did set tells him every message, by
    /// its id. One he muted isn't among them, whatever else it's set
    /// to: it tells him of nothing, so there's nothing of its to judge,
    /// and he mutes many more than he sets. Nor is one set to a word
    /// this doesn't know, which is read as one he set nothing for
    /// rather than guessed to be less.
    set: BTreeMap<String, bool>,
    /// How Slack has each conversation set, by its id, as the journal
    /// may hold it.
    worded: BTreeMap<String, String>,
    /// How it has a channel he set nothing for set, said the same way.
    global: String,
    /// What his settings are kept under, by Slack's names for them.
    under: String,
    /// How many conversations that aren't one person's are set to each
    /// word of `desktop`, or to no word of Slack's: those not muted,
    /// then those muted.
    counted: BTreeMap<String, (usize, usize)>,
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

    /// What the journal says where Slack told him of a post in the
    /// channel `id` that names nobody, which it does of a channel that
    /// tells him every message: how it has that channel set. What one
    /// he set nothing for is set as is said with them all, so a change
    /// to that says no channel again.
    #[must_use]
    pub fn told(&self, id: &str) -> String {
        let set = self.worded.get(id).map_or_else(
            || "has nothing set for it".to_owned(),
            |set| format!("has it set as {set}"),
        );
        format!("Slack told Joel of a post that names nobody in the channel {id}: it {set}")
    }

    /// What the journal says of them all: what his settings are kept
    /// under, how many conversations are set to each word, how many of
    /// those he muted, and how one he set nothing for is set.
    #[must_use]
    pub fn summed(&self) -> String {
        let each: Vec<String> = self
            .counted
            .iter()
            .map(|(word, (heard, muted))| format!("{word} {heard} and {muted} muted"))
            .collect();
        format!(
            "Slack holds what Joel set under {}: of the conversations that aren't one \
             person's, by what desktop is set to, {}; one he set nothing for is set as {}",
            self.under,
            if each.is_empty() {
                "none".to_owned()
            } else {
                each.join(", ")
            },
            self.global
        )
    }
}

/// Whether `word` is one of Slack's own for a setting, by its shape:
/// short, in small letters, digits and underscores.
fn plain(word: &str) -> bool {
    let letter = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'_';
    !word.is_empty() && word.len() <= 32 && word.bytes().all(letter)
}

/// What `of` holds, as the journal may hold it: each setting by
/// Slack's name for it, in their order, `NAMES` at most, and how many
/// more it holds that aren't said, for being past those or under no
/// name of Slack's shape. What one is set to is said only for those
/// of `LOUD`, and none with `named` alone.
fn shape(of: Option<&Value>, named: bool) -> String {
    let Some(of) = of.and_then(Value::as_object) else {
        return "nothing that reads".to_owned();
    };
    let mut said: Vec<String> = of
        .iter()
        .filter(|(name, _)| plain(name))
        .map(|(name, set)| {
            let loud = !named && LOUD.contains(&name.as_str());
            match set {
                Value::String(word) if loud && plain(word) => format!("{name}={word}"),
                Value::Bool(set) if loud => format!("{name}={set}"),
                _ => name.clone(),
            }
        })
        .collect();
    said.sort();
    said.truncate(NAMES);
    let more = of.len() - said.len();
    match (said.is_empty(), more) {
        (true, 0) => "nothing".to_owned(),
        (true, more) => format!("{more} it can't say"),
        (false, 0) => said.join(" "),
        (false, more) => format!("{} and {more} more", said.join(" ")),
    }
}

/// Which conversations tell him every message, from Slack's answer to
/// `users.prefs.get`.
///
/// # Errors
///
/// Slack's refusal, and what it answered where that holds no settings
/// that read, since settings not read are no settings to judge by. An
/// account that set nothing for any conversation is no such answer:
/// Slack may then hold no `channels` at all, or an empty list in the
/// map's place, and either reads as none set.
pub fn every(said: &Value) -> Result<Every, Refused> {
    let unread = || Refused::Unreachable("Slack's preferences hold no settings that read".into());
    let kept = answered(said)?
        .pointer("/prefs/all_notifications_prefs")
        .and_then(Value::as_str)
        .ok_or_else(unread)?;
    let kept: Value = serde_json::from_str(kept).map_err(|_| unread())?;
    let desktop = |of: &Value| match of.get("desktop").and_then(Value::as_str)? {
        EVERYTHING => Some(true),
        less if LESS.contains(&less) => Some(false),
        _ => None,
    };
    let unset = kept
        .pointer("/global/global_desktop")
        .and_then(Value::as_str)
        .ok_or_else(unread)?;
    let none = serde_json::Map::new();
    let channels = match kept.get("channels") {
        Some(Value::Object(channels)) => channels,
        Some(Value::Array(none_set)) if none_set.is_empty() => &none,
        None => &none,
        Some(_) => return Err(unread()),
    };
    let muted = |of: &Value| of.get("muted").and_then(Value::as_bool) == Some(true);
    let set = channels
        .iter()
        .filter_map(|(id, of)| {
            desktop(of)
                .filter(|_| !muted(of))
                .map(|every| (id.clone(), every))
        })
        .collect();
    let mut counted = BTreeMap::<String, (usize, usize)>::new();
    let theirs = channels.iter().filter(|(id, _)| !id.starts_with('D'));
    for (_, of) in theirs {
        let word = of.get("desktop").and_then(Value::as_str);
        let word = word.filter(|word| plain(word)).unwrap_or("no word");
        let (heard, hushed) = counted.entry(word.to_owned()).or_default();
        *(if muted(of) { hushed } else { heard }) += 1;
    }
    let worded = channels
        .iter()
        .map(|(id, of)| (id.clone(), shape(Some(of), false)));
    Ok(Every {
        unset: unset == EVERYTHING,
        set,
        worded: worded.collect(),
        global: shape(kept.get("global"), false),
        under: shape(Some(&kept), true),
        counted,
    })
}

/// The names a mention of him reads as, from Slack's answer to
/// `users.info` for his own id: the name he shows, his handle and his
/// whole name, each once.
///
/// # Errors
///
/// Slack's refusal, and a profile that holds no name: with none of his
/// names a mention can't be told from a thread's reply, so it's no
/// reading to judge by.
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
    if names.is_empty() {
        return Err(Refused::Unreachable("Slack's profile holds no name".into()));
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
                "C8": {"desktop": "default"},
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
        // One with nothing set for the desktop, or a word for it that
        // isn't known, is as any he set nothing for, and is neither; nor
        // is one he muted.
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
        assert!(refused(&prefs(&json!({"global": {}}))), "nothing for all");
        let global = json!({"global_desktop": "mentions_dms"});
        let listed = json!({"global": global, "channels": ["C1"]});
        assert!(refused(&prefs(&listed)), "channels in no map");
        // An account that set nothing for any conversation holds none,
        // which is a reading: no channel is set.
        for unset in [
            json!({"global": global}),
            json!({"global": global, "channels": []}),
        ] {
            let every = every(&prefs(&unset)).expect("it reads");
            let set = every.channels(true).chain(every.channels(false));
            assert_eq!(set.count(), 0, "{unset}");
            assert!(!every.unset, "{unset}");
        }
        let faulted = json!({"ok": false, "error": "fatal_error"});
        assert!(refused(&faulted), "a fault of Slack's read as settings");
        let signed_out = json!({"ok": false, "error": "invalid_auth"});
        assert_eq!(every(&signed_out), Err(Refused::SignedOut), "the sign-in");
    }

    #[test]
    fn how_slack_has_a_channel_set_is_said_by_each_settings_name_and_how_loud_it_is() {
        let mut held = kept("mentions_dms");
        // Words he wrote, a name that's no setting's and a word that's
        // none of Slack's are never said.
        held["global"]["global_keywords"] = json!("kelp");
        held["channels"]["C4"]["Why Not"] = json!(true);
        held["channels"]["C8"]["desktop"] = json!("Some Words");
        // Nor is what a setting this doesn't name as loud is set to,
        // one word though it be, nor a name longer than Slack's are.
        held["global"]["keywords_desktop"] = json!("kelp");
        held["channels"]["C2"]["x".repeat(33)] = json!(true);
        let every = every(&prefs(&held)).expect("it reads");
        let unset = "global_desktop=mentions_dms global_keywords global_mpdm_desktop=everything \
                     keywords_desktop";
        let told = |id: &str, set: &str| {
            format!("Slack told Joel of a post that names nobody in the channel {id}: it {set}")
        };
        let muted = "has it set as desktop=everything muted=true";
        assert_eq!(every.told("C3"), told("C3", muted));
        let phone = "has it set as mobile=everything muted=false and 1 more";
        assert_eq!(every.told("C4"), told("C4", phone));
        let long = "has it set as desktop=mentions_dms and 1 more";
        assert_eq!(every.told("C2"), told("C2", long));
        assert_eq!(every.told("C8"), told("C8", "has it set as desktop"));
        assert_eq!(every.told("C9"), told("C9", "has nothing set for it"));
        // A person's conversation is counted with none of them.
        assert_eq!(
            every.summed(),
            format!(
                "Slack holds what Joel set under channels global: of the conversations that \
                 aren't one person's, by what desktop is set to, everything 2 and 1 muted, \
                 mentions_dms 1 and 0 muted, no word 2 and 0 muted, nothing 1 and 0 muted; one \
                 he set nothing for is set as {unset}"
            )
        );
        let none = json!({"global": {"global_desktop": "nothing"}, "Why Not": 1});
        assert_eq!(
            super::every(&prefs(&none)).expect("it reads").summed(),
            "Slack holds what Joel set under global and 1 more: of the conversations that \
             aren't one person's, by what desktop is set to, none; one he set nothing for is \
             set as global_desktop=nothing"
        );
    }

    #[test]
    fn a_line_of_settings_holds_sixteen_names_and_counts_the_rest() {
        assert_eq!(shape(None, false), "nothing that reads");
        assert_eq!(shape(Some(&json!("all")), false), "nothing that reads");
        assert_eq!(shape(Some(&json!({})), false), "nothing");
        let unsayable = json!({"Why Not": 1, "": 2});
        assert_eq!(shape(Some(&unsayable), false), "2 it can't say");
        let many: serde_json::Map<String, Value> = (b'a'..=b'r')
            .map(|letter| (char::from(letter).to_string(), json!(1)))
            .collect();
        let said = shape(Some(&Value::Object(many)), false);
        assert_eq!(said, "a b c d e f g h i j k l m n o p and 2 more");
        // With names alone asked for, what one is set to isn't said.
        let loud = json!({"desktop": "everything", "muted": true});
        assert_eq!(shape(Some(&loud), true), "desktop muted");
        assert_eq!(shape(Some(&loud), false), "desktop=everything muted=true");
        assert!(plain(&"x".repeat(32)), "a name of 32 letters");
        assert!(!plain(&"x".repeat(33)), "a name of 33 letters");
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
        let nameless = json!({"ok": true, "user": {"name": " ", "profile": {}}});
        assert!(names(&nameless).is_err(), "no name read as a reading");
    }
}
