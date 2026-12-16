//! What a run is told of its machine: where the stores are, where the
//! chain goes, who can open it and the signs of Joel at the machine. The
//! module writes them as one JSON file (home.nix) and the command names
//! it with --config, so a line typed by hand says only what it asks.
//!
//! A key the file holds that this doesn't read is refused, as one it
//! needs and lacks is: a setting renamed on one side alone then fails
//! at the first run, rather than backing up without it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::{Map, Value};

/// How long after rhythm last saw Joel at the machine he still counts as
/// there, where the settings name no time, as the session-log backup has
/// it.
const HERE_WITHIN: Duration = Duration::from_mins(10);

/// The keys a settings file may hold.
const KEYS: [&str; 10] = [
    "quests",
    "rules",
    "memory",
    "cleared",
    "repository",
    "remote",
    "machine",
    "recipients",
    "identities",
    "here",
];

/// The keys the signs of him may hold.
const HERE_KEYS: [&str; 4] = ["mark", "seen", "within_seconds", "call"];

/// A machine's settings.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Settings {
    /// The quest records' folder.
    pub quests: PathBuf,
    /// The rules' file.
    pub rules: PathBuf,
    /// The memory database.
    pub memory: PathBuf,
    /// Record versions read by hand and judged safe.
    pub cleared: Option<PathBuf>,
    /// The local backup repository.
    pub repository: PathBuf,
    /// Where each machine's chain is pushed, or nowhere.
    pub remote: Option<String>,
    /// This machine, naming its chain, where its host name shouldn't.
    pub machine: Option<String>,
    /// The age recipients a chain is sealed to.
    pub recipients: Vec<String>,
    /// The age identity files that open a chain.
    pub identities: Vec<PathBuf>,
    /// The signs of Joel at the machine, when nothing heavy is pushed.
    pub here: Here,
}

/// The signs of Joel at the machine a run is told, none on a machine that
/// keeps none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Here {
    /// A file that is there while someone is at the machine; relative, it
    /// is in the account's runtime folder.
    pub mark: Option<PathBuf>,
    /// The minutes he was at the machine, in seconds since 1970, the last
    /// line the latest.
    pub seen: Option<PathBuf>,
    /// How long after the last of those minutes he still counts as there.
    pub within: Duration,
    /// A program and its words, exiting 0 while a call is on and 1
    /// without one.
    pub call: Vec<String>,
}

impl Default for Here {
    fn default() -> Here {
        Here {
            mark: None,
            seen: None,
            within: HERE_WITHIN,
            call: Vec::new(),
        }
    }
}

impl Settings {
    /// The settings a file holds, or what is wrong with it.
    pub fn read(path: &Path) -> Result<Settings, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|error| format!("reading {}: {error}", path.display()))?;
        Settings::parse(&text).map_err(|wrong| format!("{}: {wrong}", path.display()))
    }

    /// The settings a file's text holds, or what is wrong with it.
    pub fn parse(text: &str) -> Result<Settings, String> {
        let value: Value =
            serde_json::from_str(text).map_err(|error| format!("it isn't JSON: {error}"))?;
        let held = value.as_object().ok_or("it holds no object of settings")?;
        only(held, &KEYS, "it")?;
        let here = match held.get("here").filter(|here| !here.is_null()) {
            None => Here::default(),
            Some(here) => {
                let here = here.as_object().ok_or("here holds no object")?;
                only(here, &HERE_KEYS, "here")?;
                Here {
                    mark: optional(here, "mark")?.map(PathBuf::from),
                    seen: optional(here, "seen")?.map(PathBuf::from),
                    within: match here.get("within_seconds").filter(|held| !held.is_null()) {
                        None => HERE_WITHIN,
                        Some(seconds) => Duration::from_secs(
                            seconds
                                .as_u64()
                                .ok_or("within_seconds isn't a count of seconds")?,
                        ),
                    },
                    call: list(here, "call")?,
                }
            }
        };
        Ok(Settings {
            quests: PathBuf::from(needed(held, "quests")?),
            rules: PathBuf::from(needed(held, "rules")?),
            memory: PathBuf::from(needed(held, "memory")?),
            cleared: optional(held, "cleared")?.map(PathBuf::from),
            repository: PathBuf::from(needed(held, "repository")?),
            remote: optional(held, "remote")?.filter(|remote| !remote.is_empty()),
            machine: optional(held, "machine")?,
            recipients: list(held, "recipients")?,
            identities: list(held, "identities")?
                .into_iter()
                .map(PathBuf::from)
                .collect(),
            here,
        })
    }
}

/// Refuses a key of `held` that isn't one of `keys`, naming it.
fn only(held: &Map<String, Value>, keys: &[&str], whose: &str) -> Result<(), String> {
    match held.keys().find(|key| !keys.contains(&key.as_str())) {
        Some(key) => Err(format!(
            "{whose} holds {key}, which quest-backup doesn't read"
        )),
        None => Ok(()),
    }
}

/// The text a key holds, or None where it holds nothing.
fn optional(held: &Map<String, Value>, key: &str) -> Result<Option<String>, String> {
    match held.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(text)) => Ok(Some(text.clone())),
        Some(_) => Err(format!("{key} isn't text")),
    }
}

/// The text a key holds, which the settings can't go without.
fn needed(held: &Map<String, Value>, key: &str) -> Result<String, String> {
    optional(held, key)?.ok_or_else(|| format!("it names no {key}"))
}

/// The texts a key lists, none where it holds nothing.
fn list(held: &Map<String, Value>, key: &str) -> Result<Vec<String>, String> {
    match held.get(key) {
        None | Some(Value::Null) => Ok(Vec::new()),
        Some(Value::Array(texts)) => texts
            .iter()
            .map(|text| {
                text.as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| format!("{key} lists something that isn't text"))
            })
            .collect(),
        Some(_) => Err(format!("{key} isn't a list")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reads_every_setting_a_machine_names() {
        let settings = Settings::parse(
            r#"{"quests": "/q", "rules": "/r.json", "memory": "/m.db", "cleared": "/c",
                "repository": "/b.git", "remote": "https://example.com/b.git",
                "machine": "laptop", "recipients": ["age1a", "age1b"],
                "identities": ["/age/tpm.txt"],
                "here": {"mark": "someone-at-the-machine", "seen": "/state/rhythm/seen",
                         "within_seconds": 300, "call": ["/bin/a-call-is-on"]}}"#,
        );

        assert_eq!(
            settings,
            Ok(Settings {
                quests: PathBuf::from("/q"),
                rules: PathBuf::from("/r.json"),
                memory: PathBuf::from("/m.db"),
                cleared: Some(PathBuf::from("/c")),
                repository: PathBuf::from("/b.git"),
                remote: Some("https://example.com/b.git".to_owned()),
                machine: Some("laptop".to_owned()),
                recipients: vec!["age1a".to_owned(), "age1b".to_owned()],
                identities: vec![PathBuf::from("/age/tpm.txt")],
                here: Here {
                    mark: Some(PathBuf::from("someone-at-the-machine")),
                    seen: Some(PathBuf::from("/state/rhythm/seen")),
                    within: Duration::from_mins(5),
                    call: vec!["/bin/a-call-is-on".to_owned()],
                },
            })
        );
    }

    #[test]
    fn test_a_machine_that_names_only_its_stores_publishes_nowhere_and_keeps_no_sign() {
        let settings = Settings::parse(
            r#"{"quests": "/q", "rules": "/r.json", "memory": "/m.db", "repository": "/b.git",
                "remote": "", "here": null}"#,
        )
        .unwrap();

        assert_eq!(settings.remote, None);
        assert_eq!(settings.here, Here::default());
        assert_eq!(settings.here.within, Duration::from_mins(10));
    }

    #[test]
    fn test_refuses_a_key_it_doesnt_read_and_a_store_left_out_by_name() {
        let renamed = Settings::parse(r#"{"quests": "/q", "repo": "/b.git"}"#);
        let lacking = Settings::parse(r#"{"quests": "/q", "rules": "/r", "memory": "/m"}"#);
        let within = Settings::parse(
            r#"{"quests": "/q", "rules": "/r", "memory": "/m", "repository": "/b",
                "here": {"within": 5}}"#,
        );

        assert_eq!(
            renamed,
            Err("it holds repo, which quest-backup doesn't read".to_owned())
        );
        assert_eq!(lacking, Err("it names no repository".to_owned()));
        assert_eq!(
            within,
            Err("here holds within, which quest-backup doesn't read".to_owned())
        );
    }
}
