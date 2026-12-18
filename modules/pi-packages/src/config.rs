//! What an update is told, from the JSON file its module writes.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::guard::Guard;

/// One package pi loads, and where it comes from.
#[derive(Debug, Clone)]
pub struct Package {
    /// Where its git repository is, as git clones it.
    pub url: String,
    /// The branch whose head is installed.
    pub branch: String,
    /// Its folder under the root: the url's host and path, as pi names a
    /// git package's folder, then the folder it is of the repository when
    /// it is one, unless the settings name another ([`Package::kept_at`]).
    pub key: PathBuf,
    /// The folder of the repository that is the package, when the
    /// repository holds more than it: only that folder's files are
    /// installed, and only a commit that moves it is a new version.
    pub folder: Option<String>,
    /// The ref whose commit is installed in place of the branch's head,
    /// when the package follows one (follows.rs).
    pub follows: Option<String>,
    /// What a swap of it waits on and is read by after, when the
    /// package is guarded (guard.rs).
    pub guard: Option<Guard>,
}

/// Whether `named` is a ref said whole: `refs`, then two names or more
/// of letters, digits, `-`, `_` and `.`, so nothing in it is a mark git
/// reads further than a name (`^`, `~`, `:`, `@{`) or an option, and
/// each a name git can hold a ref by: one it can't would read for ever
/// as a ref that names no commit yet.
fn names_a_ref(named: &str) -> bool {
    let parts: Vec<&str> = named.split('/').collect();
    // What git holds no ref by: a name that starts with a dot, ends
    // `.lock` as git writes it, or has two dots together, and a whole
    // ref that ends with a dot.
    let plain = |part: &&str| {
        !part.is_empty()
            && !part.starts_with('.')
            && part.strip_suffix(".lock").is_none()
            && !part.contains("..")
            && part
                .chars()
                .all(|mark| mark.is_ascii_alphanumeric() || matches!(mark, '-' | '_' | '.'))
    };
    parts.len() >= 3
        && parts.first() == Some(&"refs")
        && !named.ends_with('.')
        && parts.iter().all(plain)
}

/// The folders `path` names, when each is a name: none empty, `.` or
/// `..`, and nothing from the root.
fn named_folders(path: &str) -> Option<PathBuf> {
    let parts: Vec<&str> = path.trim_end_matches('/').split('/').collect();
    let named = parts
        .iter()
        .all(|part| !part.is_empty() && *part != "." && *part != "..");
    named.then(|| parts.iter().collect())
}

/// The host and path `url` names, as pi names a git package's folder:
/// read past its scheme, every slash after it and then every `.git` it
/// ends with, and counting no empty part, `.` or `..` left by that (a
/// `..` is dropped, not followed, and the module takes no url with
/// one). Two urls naming the same are one repository said two ways, as
/// they are one place under the root, not a package whose repository
/// moved (version.rs, `fetch`): the same host and path reached by
/// another scheme is the same, and one whose letters differ in case is
/// not.
#[must_use]
pub fn repository(url: &str) -> PathBuf {
    url.split_once("://")
        .map_or(url, |(_, rest)| rest)
        .trim_end_matches('/')
        .trim_end_matches(".git")
        .split('/')
        .filter(|part| !part.is_empty() && *part != "." && *part != "..")
        .collect()
}

impl Package {
    /// A package from its url, on `branch`.
    ///
    /// # Errors
    ///
    /// Says so when the url names no host and path to keep it under.
    pub fn new(url: &str, branch: &str) -> Result<Self, String> {
        let key = repository(url);
        if key.components().count() < 2 {
            return Err(format!("{url} names no host and path to keep it under"));
        }
        Ok(Self {
            url: url.to_owned(),
            branch: branch.to_owned(),
            key,
            folder: None,
            follows: None,
            guard: None,
        })
    }

    /// The package as `folder` of its repository, kept under the
    /// repository's place and then that folder.
    ///
    /// # Errors
    ///
    /// Says so when `folder` is no path of names inside the repository.
    pub fn of_folder(mut self, folder: &str) -> Result<Self, String> {
        let inside = named_folders(folder)
            .ok_or_else(|| format!("{folder} names no folder inside {}", self.url))?;
        self.key.push(&inside);
        self.folder = Some(inside.to_string_lossy().into_owned());
        Ok(self)
    }

    /// The package kept under `key` whatever its url says: a package
    /// whose repository moved keeps its mirror, its versions and the
    /// `current` every reader was given, and only where it is fetched
    /// from turns.
    ///
    /// # Errors
    ///
    /// Says so when `key` names no host and path to keep it under.
    pub fn kept_at(mut self, key: &str) -> Result<Self, String> {
        self.key = named_folders(key)
            .filter(|named| named.components().count() >= 2)
            .ok_or_else(|| format!("{key} names no host and path to keep {} under", self.url))?;
        Ok(self)
    }

    /// The package following `named`, a ref of its repository: an update
    /// takes the commit that ref names, not its branch's head.
    ///
    /// # Errors
    ///
    /// Says so when `named` is no ref said whole.
    pub fn following(mut self, named: &str) -> Result<Self, String> {
        if !names_a_ref(named) {
            return Err(format!(
                "{named:?} is no ref for {} to follow: say one whole, as refs/judged/main is",
                self.url
            ));
        }
        self.follows = Some(named.to_owned());
        Ok(self)
    }
}

/// One update's settings.
#[derive(Debug, Clone)]
pub struct Config {
    /// Where every package's mirror, versions and `current` live.
    pub root: PathBuf,
    pub packages: Vec<Package>,
    /// The programs a build runs, by absolute path.
    pub git: PathBuf,
    pub node: PathBuf,
    pub pnpm: PathBuf,
    /// The folders a build's PATH holds, which its install scripts run
    /// with: node, pnpm and git's own, and whatever the module adds.
    pub path: Vec<PathBuf>,
    /// Variables a build is given, over those it keeps from where it
    /// was started.
    pub env: Vec<(String, String)>,
}

impl Config {
    /// Read the settings the module wrote.
    ///
    /// # Errors
    ///
    /// Says which file could not be read, or which field is missing.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text =
            fs::read_to_string(file).map_err(|error| format!("{}: {error}", file.display()))?;
        let value: Value =
            serde_json::from_str(&text).map_err(|error| format!("{}: {error}", file.display()))?;
        Self::from_json(&value).map_err(|error| format!("{}: {error}", file.display()))
    }

    /// The settings a JSON value holds.
    ///
    /// # Errors
    ///
    /// Names the field that is missing or of the wrong kind.
    pub fn from_json(value: &Value) -> Result<Self, String> {
        let text = |name: &str| {
            value[name]
                .as_str()
                .map(PathBuf::from)
                .ok_or_else(|| format!("{name} is missing"))
        };
        let packages = value["packages"]
            .as_array()
            .ok_or("packages is missing")?
            .iter()
            .map(|package| {
                let url = package["url"].as_str().ok_or("a package has no url")?;
                let mut found = Package::new(url, package["branch"].as_str().unwrap_or("main"))?;
                if let Some(folder) = package["folder"].as_str() {
                    found = found.of_folder(folder)?;
                }
                if let Some(key) = package["key"].as_str() {
                    found = found.kept_at(key)?;
                }
                // A ref said as anything but text is refused: read as
                // none, the package would take its branch's head.
                found = match &package["follows"] {
                    Value::Null => found,
                    Value::String(named) => found.following(named)?,
                    other => {
                        return Err(format!(
                            "{other} is no ref for {url} to follow: say one whole, as text"
                        ));
                    }
                };
                // A guard that can't be read whole is refused, as a ref
                // is: read as none, every swap would go unasked.
                found.guard = match &package["guard"] {
                    Value::Null => None,
                    guard => Some(Guard::from_json(guard).map_err(|why| format!("{url}: {why}"))?),
                };
                Ok(found)
            })
            .collect::<Result<Vec<_>, String>>()?;
        let path = value["path"].as_array().map_or_default(|dirs| {
            dirs.iter()
                .filter_map(Value::as_str)
                .map(PathBuf::from)
                .collect()
        });
        let env = value["env"].as_object().map_or_default(|vars| {
            vars.iter()
                .filter_map(|(key, value)| {
                    value.as_str().map(|value| (key.clone(), value.to_owned()))
                })
                .collect()
        });
        Ok(Self {
            root: text("root")?,
            packages,
            git: text("git")?,
            node: text("node")?,
            pnpm: text("pnpm")?,
            path,
            env,
        })
    }
}
