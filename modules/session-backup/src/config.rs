//! What a run is told, from the JSON file its module writes.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;

use serde_json::Value;

use crate::pace::Pace;

/// Where Drive's API is, unless a test points elsewhere.
const API: &str = "https://www.googleapis.com";
/// Where a refresh token is traded for an access token.
const TOKEN: &str = "https://oauth2.googleapis.com/token";
/// How many copies of logs gone from the machine a run reads back for
/// their rows: a few minutes' work, so an hourly run stays short.
const BACKFILL_PER_RUN: usize = 100;
/// How long a log goes unwritten before it counts as settled.
const SETTLED_HOURS: u64 = 48;
/// How long to wait before each retry of a call Drive was too busy for:
/// about a minute in all, well inside the hour before the next run.
const RETRY_SECONDS: [u64; 3] = [2, 10, 30];
/// How long after rhythm last saw Joel he still counts as at the machine.
const AFTER_SECONDS: u64 = 600;
/// The away rate of a `pace` object that names none: the module's default
/// (home.nix), so settings that lose the key still leave the line to others.
const AWAY_BYTES_PER_MINUTE: u64 = 10_000_000;

/// The Drive folder every object goes in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Folder {
    /// A folder made in Drive's web page, by its id. Only a login that may
    /// use the whole of Drive can add to it.
    Given(String),
    /// A folder the backup makes itself, by its name, at the top of the
    /// account's Drive. A login that may use only the files the backup made
    /// reaches it, and nothing else in Drive.
    Own(String),
}

/// One run's settings.
#[derive(Debug, Clone)]
pub struct Config {
    /// The folder pi keeps its session logs in, a folder per directory.
    pub sessions: PathBuf,
    /// The ledger of what was sent, and beside it the scratch a seal is
    /// written to before it goes.
    pub ledger: PathBuf,
    /// The index of what each log sent holds, or `None` to send logs
    /// without one.
    pub index: Option<PathBuf>,
    /// The harness's records of its sessions, which name each one's quest.
    pub records: Option<PathBuf>,
    /// How many copies of logs gone from the machine a run reads back to
    /// give them rows.
    pub backfill: usize,
    /// The Drive folder every object goes in.
    pub folder: Folder,
    /// The machine, as its objects are named.
    pub machine: String,
    /// Who can open an object: age recipients, plugins' included.
    pub recipients: Vec<String>,
    /// The gcloud application-default login.
    pub credentials: PathBuf,
    /// The age identity files a fetch opens a copy with. Those not on this
    /// machine are passed over, so one list serves every machine.
    pub identities: Vec<PathBuf>,
    pub settled: Duration,
    /// How long a log Drive holds is kept on the machine after its last
    /// write, or `None` to keep every log.
    pub keep: Option<Duration>,
    /// The wait before each retry of a call Drive was busy for.
    pub retries: Vec<Duration>,
    /// How fast a copy goes up, with Joel at the machine and away from it,
    /// or `None` to send at whatever the line takes.
    pub pace: Option<Pace>,
    pub api: String,
    pub token: String,
}

impl Config {
    /// The settings in the JSON file at `path`.
    pub fn read(path: &Path) -> Result<Config, String> {
        let text = fs::read_to_string(path)
            .map_err(|why| format!("can't read the settings in {}: {why}", path.display()))?;
        let value: Value = serde_json::from_str(&text)
            .map_err(|why| format!("the settings in {} aren't JSON: {why}", path.display()))?;
        Config::from_json(&value)
    }

    /// The settings a JSON object gives.
    pub fn from_json(value: &Value) -> Result<Config, String> {
        let text = |key: &str| -> Result<String, String> {
            value
                .get(key)
                .and_then(Value::as_str)
                .map(str::to_owned)
                .ok_or_else(|| format!("the settings say no {key}"))
        };
        let recipients: Vec<String> = value
            .get("recipients")
            .and_then(Value::as_array)
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default();
        if recipients.is_empty() {
            return Err("the settings name no recipient, so nothing could open a backup".into());
        }
        let hours = value
            .get("settledHours")
            .and_then(Value::as_u64)
            .unwrap_or(SETTLED_HOURS);
        let keep = value
            .get("keepDays")
            .and_then(Value::as_u64)
            .filter(|days| *days > 0)
            .map(|days| Duration::from_hours(days * 24));
        let folder = match (text("folder"), text("ownFolder")) {
            (Ok(id), Err(_)) => Folder::Given(id),
            (Err(_), Ok(name)) => Folder::Own(name),
            (Ok(_), Ok(_)) => {
                return Err("the settings name a folder and an own folder; name one".into());
            }
            (Err(_), Err(_)) => return Err("the settings name no folder".into()),
        };
        let retries = value
            .get("retrySeconds")
            .and_then(Value::as_array)
            .map_or_else(
                || RETRY_SECONDS.to_vec(),
                |all| all.iter().filter_map(Value::as_u64).collect(),
            )
            .into_iter()
            .map(Duration::from_secs)
            .collect();
        Ok(Config {
            sessions: text("sessions")?.into(),
            ledger: text("ledger")?.into(),
            index: text("index").ok().map(PathBuf::from),
            records: text("records").ok().map(PathBuf::from),
            backfill: value
                .get("backfillPerRun")
                .and_then(Value::as_u64)
                .and_then(|most| usize::try_from(most).ok())
                .unwrap_or(BACKFILL_PER_RUN),
            folder,
            machine: text("machine")?,
            recipients,
            credentials: text("credentials")?.into(),
            identities: value
                .get("identities")
                .and_then(Value::as_array)
                .map(|all| {
                    all.iter()
                        .filter_map(Value::as_str)
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default(),
            settled: Duration::from_hours(hours),
            keep,
            retries,
            pace: value.get("pace").and_then(pace),
            api: text("api").unwrap_or_else(|_| API.into()),
            token: text("token").unwrap_or_else(|_| TOKEN.into()),
        })
    }
}

/// The pace the settings' `pace` object gives, or `None` for no object.
/// His rate is there only as a number above nothing. The away rate is
/// left out only by a null: an object that doesn't name it, or names
/// what is no rate, is held to `AWAY_BYTES_PER_MINUTE`, so a key lost or
/// misread never sends an away copy unpaced. A relative `mark` is in the
/// account's runtime folder, which only the running account knows, so a
/// module can name it.
fn pace(value: &Value) -> Option<Pace> {
    if !value.is_object() {
        return None;
    }
    let rate = |key: &str| {
        value
            .get(key)
            .and_then(Value::as_u64)
            .filter(|rate| *rate > 0)
    };
    let per_minute = rate("bytesPerMinute");
    let away_per_minute = match value.get("awayBytesPerMinute") {
        Some(Value::Null) => None,
        _ => rate("awayBytesPerMinute").or(Some(AWAY_BYTES_PER_MINUTE)),
    };
    if per_minute.is_none() && away_per_minute.is_none() {
        return None;
    }
    let path = |key: &str| value.get(key).and_then(Value::as_str).map(PathBuf::from);
    let mark = path("mark").and_then(|mark| {
        if mark.is_absolute() {
            Some(mark)
        } else {
            std::env::var_os("XDG_RUNTIME_DIR").map(|runtime| PathBuf::from(runtime).join(mark))
        }
    });
    Some(Pace {
        per_minute,
        away_per_minute,
        mark,
        seen: path("seen"),
        after: Duration::from_secs(
            value
                .get("afterSeconds")
                .and_then(Value::as_u64)
                .unwrap_or(AFTER_SECONDS),
        ),
        call: value
            .get("call")
            .and_then(Value::as_array)
            .map(|all| {
                all.iter()
                    .filter_map(Value::as_str)
                    .map(str::to_owned)
                    .collect()
            })
            .unwrap_or_default(),
    })
}
