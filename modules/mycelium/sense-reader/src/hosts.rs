//! What the machine tells the reader of each host: the programs that read
//! it, the credential they are handed and how often it may be read. It is
//! a file of the Nix store the unit names, written from
//! `jitsusama.mycelium.readers` (../readers/default.nix), never one the account
//! could change.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::Deserialize;

/// Every host the machine names a reader for, by the name its units have.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Told {
    pub hosts: BTreeMap<String, Host>,
}

/// What reads one host.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Host {
    /// Its programs, by their absolute paths, in the order they are run.
    pub programs: Vec<PathBuf>,
    /// The name systemd loaded its credential under, or none.
    pub credential: Option<String>,
    /// The seconds that pass, at least, between two reads of it.
    pub every: u64,
}

impl Told {
    /// What `file` tells, or why it tells nothing: a file that can't be
    /// read whole, a program not named by an absolute path, or a
    /// credential whose name could leave the folder credentials are in.
    pub fn read(file: &Path) -> Result<Self, String> {
        let text = fs::read_to_string(file).map_err(|why| why.to_string())?;
        let told: Self = serde_json::from_str(&text).map_err(|why| why.to_string())?;
        for (name, host) in &told.hosts {
            if let Some(program) = host.programs.iter().find(|program| !program.is_absolute()) {
                return Err(format!(
                    "{name}'s program {} isn't named by an absolute path",
                    program.display()
                ));
            }
            if host
                .credential
                .as_deref()
                .is_some_and(|name| !is_plain(name))
            {
                return Err(format!("{name}'s credential isn't a plain name"));
            }
        }
        Ok(told)
    }
}

/// Whether `name` is one file's name and no path: letters, digits, `.`,
/// `_` and `-`, opening with a letter or digit.
fn is_plain(name: &str) -> bool {
    name.bytes()
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|each| each.is_ascii_alphanumeric() || matches!(each, b'.' | b'_' | b'-'))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(text: &str) -> Result<Told, String> {
        let folder = tempfile::tempdir().expect("a folder");
        let file = folder.path().join("hosts.json");
        fs::write(&file, text).expect("the file is written");
        Told::read(&file)
    }

    #[test]
    fn a_host_is_told_with_its_programs_its_credential_and_its_pace() {
        let told = told(
            r#"{"hosts": {"git.example": {"programs": ["/bin/forge", "/bin/advice"],
                "credential": "forge-token", "every": 120}}}"#,
        )
        .expect("it is told");
        assert_eq!(
            told.hosts["git.example"],
            Host {
                programs: vec!["/bin/forge".into(), "/bin/advice".into()],
                credential: Some("forge-token".to_owned()),
                every: 120,
            }
        );
    }

    #[test]
    fn a_file_that_says_anything_else_tells_nothing() {
        for (text, why) in [
            ("", "EOF"),
            (r#"{"hosts": {}, "more": 1}"#, "unknown field"),
            (
                r#"{"hosts": {"a": {"programs": ["forge"], "credential": null, "every": 60}}}"#,
                "absolute path",
            ),
            (
                r#"{"hosts": {"a": {"programs": [], "credential": "../key", "every": 60}}}"#,
                "plain name",
            ),
            (
                r#"{"hosts": {"a": {"programs": [], "credential": null}}}"#,
                "missing field `every`",
            ),
        ] {
            let refused = told(text).expect_err("it tells nothing");
            assert!(refused.contains(why), "{text} was refused for {refused}");
        }
    }

    #[test]
    fn a_file_that_isnt_there_tells_nothing_and_says_so() {
        let refused = Told::read(Path::new("/nonexistent/hosts.json")).expect_err("it isn't there");
        assert!(refused.contains("No such file"), "{refused}");
    }
}
