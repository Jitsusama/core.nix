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
//! they had. After a boot that file is gone, so `addressed` says with
//! them whether the rounds are still naming the conversations he's
//! read, `learning`: until they've named them all the list may be short
//! of a bot it knew before, and the notices daemon, which keeps what it
//! was last told, holds to those too meanwhile, but for any said in
//! `notBots`, the bots a person goes by the name of, which it would
//! otherwise hold a person silent by. Read on 2026-12-16: of
//! Joel's 85 direct messages 14 were a bot's, each with a real name and
//! none with a name it shows, and each of the three a machine typed was
//! one of them by that name.
//!
//! Anybody who may add a program to the workspace names it, so a bot
//! that goes by the name of a person he has a direct message with is
//! said as none: a person silenced costs more than a bot that knocks.
//! Slack's own bot isn't marked one and is left a person: it's who
//! reminds him of what he asked it to.
//!
//! Known wrong: a bot's message before a round first names it knocks;
//! one renamed is learned by its new name only once the daemon starts
//! again, since a conversation is named once a run; none is ever
//! forgotten; and a person is told from a bot by the whole name of
//! their profile alone, and only once a round has named their direct
//! message, so one whose notices name them otherwise, or who is named
//! after the bot is said, is counted as the bot that took their name.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use serde_json::{Value, json};

use crate::Refused;
use crate::done::{stopped, write};
use crate::unreads::{Name, With, answered};

/// Whose a direct message is, from `users.info`: their name in Slack,
/// none where Slack gives none, and whether they're a bot, as `is_bot`
/// says.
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
    let with = match said.pointer("/user/is_bot").and_then(Value::as_bool) {
        Some(true) => With::Bot,
        _ => With::Person,
    };
    Ok(Name { name, with })
}

/// Names, by the id of the workspace they're of.
type Names = BTreeMap<String, BTreeSet<String>>;

/// The bots known, shared by the rounds that learn them and the asks
/// that say them.
#[derive(Clone, Default)]
pub struct Bots(Arc<Mutex<Known>>);

#[derive(Default)]
struct Known {
    bots: Names,
    /// The people his direct messages are with, as this run named
    /// them, which no bot is said by the name of.
    people: Names,
    /// Where the bots are kept through a restart, where they are.
    file: Option<PathBuf>,
    /// Whether a bot was learned since they were last kept.
    unkept: bool,
    /// Whether the journal said they can't be kept, so it says so once
    /// and not at every round until they can.
    failed: bool,
    /// The workspaces this run's rounds have named every conversation
    /// he's read of, so no bot among them is still to be learned.
    settled: BTreeSet<String>,
}

impl Bots {
    fn lock(&self) -> MutexGuard<'_, Known> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Those an earlier run kept in `file`, to be kept there as more are
    /// learned; none from no file, or one that doesn't read as it's
    /// written, which is said, as a file not yet there isn't: that's a
    /// first run.
    #[must_use]
    pub fn kept_in(file: Option<PathBuf>) -> Bots {
        let bots = Bots::default();
        match file.as_deref().map(std::fs::read_to_string) {
            None => {}
            Some(Err(error)) if error.kind() == std::io::ErrorKind::NotFound => {}
            Some(Err(error)) => eprintln!("<4>couldn't read the bots known: {error}"),
            Some(Ok(text)) => {
                if let Err(how) = bots.take(&text) {
                    eprintln!("<4>the bots known aren't as they were kept: {how}");
                }
            }
        }
        bots.lock().file = file;
        bots
    }

    /// Takes those an earlier run kept, as `keep` wrote them, or says
    /// where they stopped reading as that, and takes none.
    fn take(&self, kept: &str) -> Result<(), String> {
        let names: Names = serde_json::from_str(kept).map_err(|error| stopped(&error))?;
        let mut known = self.lock();
        for (team, bots) in names {
            known.bots.entry(team).or_default().extend(bots);
        }
        Ok(())
    }

    /// Learns who the direct message `called` names is with, in the
    /// workspace `team`: a bot, or a person. A channel's name is
    /// nobody's.
    pub fn learn(&self, team: &str, called: &Name) {
        let mut known = self.lock();
        let names = match called.with {
            With::Bot => &mut known.bots,
            With::Person => &mut known.people,
            With::Many => return,
        };
        let names = names.entry(team.to_owned()).or_default();
        let new = names.insert(called.name.clone());
        known.unkept |= new && called.with == With::Bot;
    }

    /// The rounds have named every conversation he's read in the
    /// workspace `team`, for the rest of this run: one read later is
    /// named the round it's first seen in.
    pub fn settle(&self, team: &str) {
        self.lock().settled.insert(team.to_owned());
    }

    /// Whether the rounds are still naming the conversations he's read
    /// in the workspace `team` since this started, so a bot known
    /// before may not be said yet.
    #[must_use]
    pub fn learning(&self, team: &str) -> bool {
        !self.lock().settled.contains(team)
    }

    /// The bots of the workspace `team`, in order, but for any that
    /// goes by a person's name there.
    #[must_use]
    pub fn of(&self, team: &str) -> Vec<String> {
        self.named(team, false)
    }

    /// The bots of the workspace `team` that a person goes by the name
    /// of, in order, which `of` leaves out: said too, so one that was
    /// said a bot before isn't held to as one.
    #[must_use]
    pub fn not_bots(&self, team: &str) -> Vec<String> {
        self.named(team, true)
    }

    /// The bots of `team` that a person there does, or doesn't, go by
    /// the name of.
    fn named(&self, team: &str, as_a_person: bool) -> Vec<String> {
        let known = self.lock();
        let person = |bot: &&String| {
            let people = known.people.get(team);
            people.is_some_and(|people| people.contains(*bot))
        };
        let bots = known.bots.get(team).into_iter().flatten();
        bots.filter(|bot| person(bot) == as_a_person)
            .cloned()
            .collect()
    }

    /// Keeps them in their file, written whole for its owner alone,
    /// where there's one and a bot was learned since they were last
    /// kept. A file that can't be written is tried again each time,
    /// and said once until it can.
    pub fn keep(&self) {
        let mut known = self.lock();
        let Some(file) = known.file.clone().filter(|_| known.unkept) else {
            return;
        };
        match write(&file, &json!(known.bots).to_string()) {
            Ok(()) => {
                known.unkept = false;
                known.failed = false;
            }
            Err(error) => {
                if !std::mem::replace(&mut known.failed, true) {
                    eprintln!("<4>couldn't keep the bots known: {error}");
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    fn named(name: &str, with: With) -> Name {
        Name {
            name: name.to_owned(),
            with,
        }
    }

    fn folder(test: &str) -> PathBuf {
        let folder = std::env::temp_dir().join(format!("slack-bots-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_bot_is_known_in_the_workspace_it_was_learned_in_and_by_the_next_run() {
        let folder = folder("known");
        let file = folder.join("kept").join("bots.json");
        let bots = Bots::kept_in(Some(file.clone()));
        bots.keep();
        assert!(!file.exists(), "none learned, yet some kept");
        bots.learn("T1", &named("Merge Bot", With::Bot));
        bots.learn("T1", &named("Deploys", With::Bot));
        bots.learn("T2", &named("Pager", With::Bot));
        bots.learn("T2", &named("#deploys", With::Many));
        assert_eq!(bots.of("T1"), ["Deploys", "Merge Bot"]);
        // Until the rounds say every conversation is named, more may
        // come, and it says so.
        assert!(bots.learning("T1"), "one still naming said it was done");
        bots.settle("T1");
        assert!(!bots.learning("T1"), "one done naming said it wasn't");
        // Each workspace is named by rounds of its own.
        assert!(bots.learning("T2"), "another's naming was said done");
        assert_eq!(bots.of("T2"), ["Pager"]);
        assert_eq!(bots.of("T3"), Vec::<String>::new());
        bots.keep();
        let mode = |path: &std::path::Path| {
            let kept = std::fs::metadata(path).expect("it's there");
            kept.permissions().mode() & 0o777
        };
        assert_eq!(mode(&file), 0o600, "the file is for more than its owner");
        assert_eq!(mode(&folder.join("kept")), 0o700, "so is its folder");
        // One known already is nothing new to keep.
        std::fs::remove_file(&file).expect("it was kept");
        bots.learn("T1", &named("Deploys", With::Bot));
        bots.keep();
        assert!(!file.exists(), "one known was kept again");
        bots.learn("T1", &named("Standup", With::Bot));
        bots.keep();
        // What was kept is taken by the next run, beside what it learns.
        let next = Bots::kept_in(Some(file));
        next.learn("T1", &named("Retro", With::Bot));
        assert_eq!(next.of("T1"), ["Deploys", "Merge Bot", "Retro", "Standup"]);
        assert_eq!(next.of("T2"), ["Pager"]);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn a_bot_that_goes_by_a_persons_name_is_said_as_none() {
        let bots = Bots::default();
        bots.learn("T1", &named("Ada L", With::Bot));
        bots.learn("T1", &named("Deploys", With::Bot));
        bots.learn("T2", &named("Ada L", With::Bot));
        assert_eq!(bots.of("T1"), ["Ada L", "Deploys"], "before she's named");
        bots.learn("T1", &named("Ada L", With::Person));
        assert_eq!(bots.of("T1"), ["Deploys"], "a person was said a bot");
        // She's said as no bot, so nothing that held her as one does.
        assert_eq!(bots.not_bots("T1"), ["Ada L"], "she wasn't said none");
        // Another workspace's person is nobody here.
        assert_eq!(bots.of("T2"), ["Ada L"]);
        assert_eq!(bots.not_bots("T2"), Vec::<String>::new());
    }

    #[test]
    fn a_file_that_cant_be_written_is_tried_again_until_it_can() {
        let folder = folder("retried");
        std::fs::create_dir_all(&folder).expect("a folder");
        // A file where the bots' folder would be: nothing is kept there.
        let blocked = folder.join("kept");
        std::fs::write(&blocked, "").expect("a file in the way");
        let file = blocked.join("bots.json");
        let bots = Bots::kept_in(Some(file.clone()));
        bots.learn("T1", &named("Deploys", With::Bot));
        bots.keep();
        assert!(!file.exists(), "kept under a file");
        std::fs::remove_file(&blocked).expect("out of the way");
        bots.keep();
        let kept = std::fs::read_to_string(&file).expect("kept at the next try");
        assert_eq!(kept, r#"{"T1":["Deploys"]}"#);
        let _ = std::fs::remove_dir_all(folder);
    }

    #[test]
    fn whose_a_direct_message_is_says_their_name_and_whether_theyre_a_bot() {
        let user = |user: Value| whose(&json!({"ok": true, "user": user}));
        let ada = json!({"id": "U7", "name": "ada", "is_bot": false,
            "profile": {"real_name": "Ada L", "display_name": "ada"}});
        assert_eq!(user(ada), Ok(named("Ada L", With::Person)), "a person");
        // A bot shows no name of its own choosing, only its real one.
        let deploys = json!({"id": "U8", "name": "deploys", "real_name": "Deploys",
            "is_bot": true, "profile": {"real_name": "Deploys", "display_name": ""}});
        assert_eq!(user(deploys), Ok(named("Deploys", With::Bot)), "a bot");
        // One Slack doesn't mark is a person, whatever else it says, as
        // its own bot is, which reminds him of what he asked it to.
        let slackbot = json!({"id": "USLACKBOT", "name": "slackbot", "is_bot": false,
            "profile": {"real_name": "Slackbot"}});
        let unmarked = Ok(named("Slackbot", With::Person));
        assert_eq!(user(slackbot), unmarked, "Slack's own");
        let app = json!({"id": "U9", "name": "grace", "is_app_user": true});
        assert_eq!(
            user(app),
            Ok(named("grace", With::Person)),
            "one not marked"
        );
        let refused = whose(&json!({"ok": false, "error": "user_not_found"}));
        assert!(refused.is_err(), "a refusal named someone: {refused:?}");
    }

    #[test]
    fn what_wasnt_kept_by_this_is_refused_whole_and_none_of_it_said() {
        let bots = Bots::default();
        bots.learn("T1", &named("Deploys", With::Bot));
        for odd in ["", "[]", r#"{"T1": "Pager"}"#, r#"{"T1": ["Pager", 7]}"#] {
            let how = bots.take(odd).expect_err("it was taken");
            // The journal holds no word of Slack's, a bot's name among
            // them, which serde's own words for it would quote.
            assert!(!how.contains("Pager"), "{odd:?} was said: {how}");
            assert!(how.contains("line 1"), "where it stopped wasn't: {how}");
        }
        assert_eq!(bots.of("T1"), ["Deploys"]);
    }
}
