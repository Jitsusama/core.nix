//! The roots a stored path is written against, so a record made on one
//! machine names the same place on another: /Users/someone/work on a
//! Mac and /home/someone/work on Linux are both $HOME/work. The XDG roots
//! and TMPDIR sit under HOME or elsewhere, and the longest root that holds
//! a path wins.

use std::sync::LazyLock;

use regex::Regex;

use crate::text;

/// The placeholders, in the order a placeholder is looked for.
const PLACEHOLDERS: [&str; 5] = [
    "HOME",
    "XDG_DATA_HOME",
    "XDG_STATE_HOME",
    "XDG_CACHE_HOME",
    "TMPDIR",
];

/// The temporary folder Node's `os.tmpdir()` answers off macOS when TMPDIR
/// isn't set. A root paths are written against; nothing is made there.
const DEFAULT_TEMP: &str = "/tmp";

/// The roots a machine's paths are written against, each beside its
/// placeholder's name.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Places {
    roots: Vec<(String, String)>,
}

impl Places {
    /// Places with these roots, by placeholder name.
    pub fn new(roots: &[(&str, &str)]) -> Places {
        Places {
            roots: roots
                .iter()
                .map(|(name, root)| ((*name).to_owned(), (*root).to_owned()))
                .collect(),
        }
    }

    /// The roots on this machine, from its environment.
    pub fn here() -> Places {
        Places::from_environment(|name| std::env::var(name).ok(), crate::system::macos_temp)
    }

    /// The roots an environment names, with the XDG defaults where a
    /// variable isn't set.
    ///
    /// Without TMPDIR it's the per-user folder macOS gives every login,
    /// which launchd doesn't always pass on, and /tmp elsewhere, as Node's
    /// `os.tmpdir()` answers, so a run from launchd and one from a shell
    /// write the same paths the same way. macOS is asked only then.
    pub fn from_environment(
        variable: impl Fn(&str) -> Option<String>,
        darwin_temp: impl FnOnce() -> Option<String>,
    ) -> Places {
        let set = |name: &str| variable(name).filter(|value| !value.is_empty());
        let home = set("HOME").unwrap_or_else(|| {
            std::env::home_dir()
                .map_or_else(String::new, |home| home.to_string_lossy().into_owned())
        });
        let temp = set("TMPDIR")
            .or_else(|| darwin_temp().filter(|temp| !temp.is_empty()))
            .unwrap_or_else(|| DEFAULT_TEMP.to_owned());
        let default = |name: &str| match name {
            "HOME" => home.clone(),
            "XDG_DATA_HOME" => format!("{home}/.local/share"),
            "XDG_STATE_HOME" => format!("{home}/.local/state"),
            "XDG_CACHE_HOME" => format!("{home}/.cache"),
            _ => temp.clone(),
        };
        let roots = PLACEHOLDERS
            .iter()
            .filter_map(|name| {
                let value = set(name).unwrap_or_else(|| default(name));
                let root = value.trim_end_matches('/');
                root.starts_with('/')
                    .then(|| ((*name).to_owned(), root.to_owned()))
            })
            .collect();
        Places { roots }
    }

    /// A path written against the longest root that holds it, or as it was.
    pub fn contract(&self, path: &str) -> String {
        let mut longest: Option<&(String, String)> = None;
        for entry in &self.roots {
            let (_, root) = entry;
            let holds = path == root
                || path
                    .strip_prefix(root.as_str())
                    .is_some_and(|rest| rest.starts_with('/'));
            if holds && longest.is_none_or(|(_, best)| root.len() > best.len()) {
                longest = Some(entry);
            }
        }
        match longest {
            Some((name, root)) => format!("${name}{}", &path[root.len()..]),
            None => path.to_owned(),
        }
    }

    /// A path named against a placeholder written out for this machine, or
    /// as it was.
    pub fn expand(&self, path: &str) -> String {
        for (name, root) in &self.roots {
            let token = format!("${name}");
            if let Some(rest) = path.strip_prefix(&token)
                && (rest.is_empty() || rest.starts_with('/'))
            {
                return format!("{root}{rest}");
            }
        }
        path.to_owned()
    }
}

// A scalar in YAML frontmatter, as a key's value or as a list item. The
// harness writes the frontmatter and people write the prose, so every value
// there that names a place under a root is rewritten, whatever its key: a
// field the harness adds later is covered without anyone listing it here.
// Whitespace is Unicode's and the information separators, as text::is_space
// counts it.
static FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<lead>[\s\x1c-\x1f]*(?:- )?[A-Za-z0-9_-]+:[ \t]+)(?P<value>[^\s\x1c-\x1f].*?)[\s\x1c-\x1f]*$")
        .expect("the field pattern is valid")
});
static ITEM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"^(?P<lead>[\s\x1c-\x1f]*- )(?P<value>[^\s\x1c-\x1f:][^:]*?)[\s\x1c-\x1f]*$")
        .expect("the item pattern is valid")
});

/// A document with each value in its frontmatter rewritten, its prose left
/// as written. Rewrite returns a value it has nothing to say about as it
/// was.
pub fn rewrite_paths(text: &str, rewrite: impl Fn(&str) -> String) -> String {
    let mut lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    if text::strip_end(&lines[0]) != "---" {
        return text.to_owned();
    }
    for line in lines.iter_mut().skip(1) {
        if text::strip_end(line) == "---" {
            break;
        }
        let matched = FIELD.captures(line).or_else(|| ITEM.captures(line));
        if let Some(matched) = matched {
            *line = format!(
                "{}{}",
                &matched["lead"],
                requoted(&matched["value"], &rewrite)
            );
        }
    }
    lines.join("\n")
}

/// A frontmatter value rewritten, keeping the quotes around it when it has
/// them.
fn requoted(value: &str, rewrite: impl Fn(&str) -> String) -> String {
    let quoted = value.chars().count() > 1
        && value.starts_with(['\'', '"'])
        && value.chars().last() == value.chars().next();
    if quoted {
        let quote = &value[..1];
        format!("{quote}{}{quote}", rewrite(&value[1..value.len() - 1]))
    } else {
        rewrite(value)
    }
}

/// A document as it's stored, its frontmatter paths written against the
/// roots, or None when it's stored byte for byte: there's nothing to
/// rewrite, or it isn't text.
pub fn contracted_document(data: &[u8], places: &Places) -> Option<Vec<u8>> {
    let text = std::str::from_utf8(data).ok()?;
    let contracted = rewrite_paths(text, |path| places.contract(path));
    (contracted != text).then(|| contracted.into_bytes())
}

/// A stored document with its frontmatter paths written out for this
/// machine, or the bytes as they were when they aren't text.
pub fn expanded_document(data: Vec<u8>, places: &Places) -> Vec<u8> {
    match String::from_utf8(data) {
        Ok(text) => rewrite_paths(&text, |path| places.expand(path)).into_bytes(),
        Err(error) => error.into_bytes(),
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::testing::QUEST;

    pub(crate) fn mac() -> Places {
        Places::new(&[
            ("HOME", "/Users/someone"),
            ("XDG_DATA_HOME", "/Users/someone/.local/share"),
            ("XDG_STATE_HOME", "/Users/someone/.local/state"),
            ("TMPDIR", "/var/folders/xb/T"),
        ])
    }

    /// Linux's temporary folder, as a root paths are written against.
    pub(crate) const LINUX_TEMP: &str = "/tmp";

    /// The roots an environment of these variables names, macOS not asked.
    pub(crate) fn places_of(variables: &[(&str, &str)]) -> Places {
        Places::from_environment(
            |name| {
                variables
                    .iter()
                    .find(|(set, _)| *set == name)
                    .map(|(_, value)| (*value).to_owned())
            },
            || None,
        )
    }

    /// A quest README as the harness writes it, with the paths it stores.
    pub(crate) fn readme(quest: &str, home: &str, tmp: &str) -> String {
        format!(
            r#"---
id: {quest}
aliases:
  - type: git-worktree
    value: {home}/src/core.nix
  - type: github-pr
    value: Jitsusama/core.nix#95
  - type: zone
    value: //a/zone
  - type: note
    value: {home}/notes.md
laterField: {home}/a/field/the/harness/adds/later
listed:
  - {home}/in/a/list
  - "{home}/quoted/in/a/list"
sessions:
  - id: 01a1
    cwd: "{home}/work/trees/root/src"
    terminal:
      value: "2"
      scope: {home}/.local/share/wezterm/gui-sock-856
trees:
  - path: {home}/.local/state/pi/work/trees/core
    repoRoot: '{home}/src/core.nix'
scratchDir: {tmp}/pi-quest-{quest}-L5JTaX
---
# A Quest

The clone is at {home}/src/core.nix, and that stays as written.
"#
        )
    }

    #[test]
    fn test_writes_a_path_against_the_longest_root_that_holds_it() {
        let mac = mac();
        assert_eq!(mac.contract("/Users/someone/work"), "$HOME/work");
        assert_eq!(
            mac.contract("/Users/someone/.local/state/pi"),
            "$XDG_STATE_HOME/pi"
        );
        assert_eq!(mac.contract("/Users/someone"), "$HOME");
        assert_eq!(
            mac.contract("/var/folders/xb/T/pi-quest"),
            "$TMPDIR/pi-quest"
        );
    }

    #[test]
    fn test_leaves_a_path_outside_every_root_alone() {
        let mac = mac();
        assert_eq!(
            mac.contract("/Users/someoneelse/work"),
            "/Users/someoneelse/work"
        );
        assert_eq!(mac.contract("//a/zone"), "//a/zone");
        assert_eq!(
            mac.contract("Jitsusama/core.nix#95"),
            "Jitsusama/core.nix#95"
        );
    }

    #[test]
    fn test_expands_a_placeholder_for_this_machine() {
        let linux = places_of(&[("HOME", "/home/jitsusama")]);
        assert_eq!(linux.expand("$HOME/work"), "/home/jitsusama/work");
        assert_eq!(
            linux.expand("$XDG_STATE_HOME/pi"),
            "/home/jitsusama/.local/state/pi"
        );
        assert_eq!(
            linux.expand("$TMPDIR/pi-quest"),
            format!("{LINUX_TEMP}/pi-quest")
        );
        assert_eq!(linux.expand("$HOMEWARD/x"), "$HOMEWARD/x");
        assert_eq!(linux.expand("/srv/x"), "/srv/x");
    }

    #[test]
    fn test_takes_this_machines_variables_over_the_defaults() {
        let places = places_of(&[
            ("HOME", "/h"),
            ("XDG_DATA_HOME", "/data/"),
            ("TMPDIR", "/t/"),
        ]);
        assert_eq!(places.contract("/data/pi"), "$XDG_DATA_HOME/pi");
        assert_eq!(places.contract("/t/x"), "$TMPDIR/x");
        assert_eq!(places.contract("/h/.cache/x"), "$XDG_CACHE_HOME/x");
    }

    #[test]
    fn test_rewrites_every_path_in_the_frontmatter_and_no_prose() {
        let mac = mac();
        let written = readme(QUEST, "/Users/someone", "/var/folders/xb/T");

        let stored = rewrite_paths(&written, |path| mac.contract(path));

        assert_eq!(
            stored,
            readme(QUEST, "$HOME", "$TMPDIR")
                .replace("$HOME/.local/share/wezterm", "$XDG_DATA_HOME/wezterm")
                .replace("$HOME/.local/state/pi", "$XDG_STATE_HOME/pi")
                .replace("at $HOME/src", "at /Users/someone/src")
        );
    }

    #[test]
    fn test_a_round_trip_through_another_machine_names_the_same_places() {
        let mac = mac();
        let written = readme(QUEST, "/Users/someone", "/var/folders/xb/T");
        let linux = places_of(&[("HOME", "/home/someone"), ("TMPDIR", LINUX_TEMP)]);

        let there = rewrite_paths(
            &rewrite_paths(&written, |path| mac.contract(path)),
            |path| linux.expand(path),
        );
        let back = rewrite_paths(
            &rewrite_paths(&there, |path| linux.contract(path)),
            |path| mac.expand(path),
        );

        assert!(
            there.contains("laterField: /home/someone/a/field"),
            "{there}"
        );
        assert!(
            there.contains("  - \"/home/someone/quoted/in/a/list\""),
            "{there}"
        );
        assert_eq!(back, written);
    }

    #[test]
    fn test_asks_macos_for_its_temporary_folder_when_tmpdir_is_unset() {
        let only_home = |name: &str| (name == "HOME").then(|| "/Users/someone".to_owned());
        let places =
            Places::from_environment(only_home, || Some("/var/folders/xb/abc/T/".to_owned()));
        assert_eq!(
            places.contract("/var/folders/xb/abc/T/pi-quest"),
            "$TMPDIR/pi-quest"
        );

        let set = |name: &str| match name {
            "HOME" => Some("/h".to_owned()),
            "TMPDIR" => Some("/t".to_owned()),
            _ => None,
        };
        let unasked = || -> Option<String> { panic!("asked macOS with TMPDIR set") };
        assert_eq!(
            Places::from_environment(set, unasked).expand("$TMPDIR/y"),
            "/t/y"
        );
    }

    #[test]
    fn test_leaves_a_readme_without_frontmatter_alone() {
        let text = "# Notes\npath: /Users/someone/x\n";
        assert_eq!(rewrite_paths(text, |path| mac().contract(path)), text);
    }
}
