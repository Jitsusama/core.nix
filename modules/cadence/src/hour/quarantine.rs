//! The net's quarantine on core's main, read as merge-net reads it
//! (tools/merge-net/src/quarantine.rs), so the hour counts what the net
//! holds: the files of its folder, one for each test, once it holds one,
//! and the one file it was only while it holds none, so a main holding both
//! counts each entry once. The folder with no test's file and the one file
//! gone holds none. A file the net would refuse, or one that doesn't show
//! or parse, leaves the list unread, as the one file broken did, rather
//! than read short.

use serde_json::Value;

const FILE: &str = "tools/merge-net/quarantine.json";
const FOLDER: &str = "tools/merge-net/quarantine/";

/// The list on `main` as one JSON list, read with `git`, which gives what
/// git printed or nothing where it failed; empty text where it's unread.
pub(super) fn on(git: &dyn Fn(&[&str]) -> Option<String>, main: &str) -> String {
    // One listing of both places, asked of the whole tree. Only a .json is
    // a test's file: a stray one, an editor's swap file or a .gitkeep,
    // mustn't make the folder win over the one file.
    let Some(listed) = git(&["ls-tree", "--name-only", "--full-tree", main, FILE, FOLDER]) else {
        return String::new();
    };
    let files: Vec<(&str, &str)> = listed
        .lines()
        .filter_map(|path| Some((path, path.strip_prefix(FOLDER)?)))
        .filter(|(_, name)| name.ends_with(".json"))
        .collect();
    if files.is_empty() {
        if listed.lines().any(|path| path == FILE) {
            return git(&["show", &format!("{main}:{FILE}")]).unwrap_or_default();
        }
        let folder_stands = listed.lines().any(|path| path.starts_with(FOLDER));
        return if folder_stands { "[]" } else { "" }.to_owned();
    }
    let read: Option<Vec<Vec<Value>>> = files
        .into_iter()
        .map(|(path, name)| held_in(name, &git(&["show", &format!("{main}:{path}")])?))
        .collect();
    read.map(|lists| Value::Array(lists.concat()).to_string())
        .unwrap_or_default()
}

/// The entries the folder's file `name` holds, or none where the net
/// refuses it: a name other than `<test>.json` for a test whose name
/// neither is empty, starts with `.` nor holds `/`, text that isn't a
/// list, a list holding nothing, or an entry naming any test but its
/// file's.
fn held_in(name: &str, text: &str) -> Option<Vec<Value>> {
    let test = name.strip_suffix(".json")?;
    if test.is_empty() || test.starts_with('.') || test.contains('/') {
        return None;
    }
    let entries: Vec<Value> = serde_json::from_str(text).ok()?;
    let own = !entries.is_empty() && entries.iter().all(|entry| entry["test"] == test);
    own.then_some(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A git that shows `files` at any commit, and lists each asked for over
    /// the whole tree: a file by its path, a folder, its path ending `/`, by
    /// what it holds. Asked without `--full-tree`, it gives nothing.
    fn shown<'a>(files: &'a [(&'a str, &'a str)]) -> impl Fn(&[&str]) -> Option<String> + 'a {
        move |arguments: &[&str]| match arguments {
            ["ls-tree", "--name-only", "--full-tree", _, asked @ ..] => Some(
                files
                    .iter()
                    .filter(|(path, _)| {
                        asked
                            .iter()
                            .any(|one| path == one || (one.ends_with('/') && path.starts_with(one)))
                    })
                    .map(|(path, _)| *path)
                    .collect::<Vec<_>>()
                    .join("\n"),
            ),
            ["show", shown] => {
                let (_, path) = shown.split_once(':')?;
                files
                    .iter()
                    .find(|(kept, _)| kept == &path)
                    .map(|(_, text)| (*text).to_owned())
            }
            _ => None,
        }
    }

    fn tests(files: &[(&str, &str)]) -> Vec<String> {
        let list: Vec<Value> = serde_json::from_str(&on(&shown(files), "main")).unwrap();
        list.iter().map(|entry| entry["test"].to_string()).collect()
    }

    const OLD: (&str, &str) = (FILE, r#"[{"test": "vm-old"}]"#);
    const NOTE: (&str, &str) = ("tools/merge-net/quarantine/README.md", "# The list");
    const A: (&str, &str) = (
        "tools/merge-net/quarantine/vm-a.json",
        r#"[{"test": "vm-a"}, {"test": "vm-a"}]"#,
    );

    #[test]
    fn the_folder_is_read_alone_wherever_main_has_it() {
        assert_eq!(
            tests(&[OLD, NOTE, A]),
            ["\"vm-a\"", "\"vm-a\""],
            "a main holding both wasn't read from the folder alone"
        );
        assert_eq!(tests(&[OLD]), ["\"vm-old\""], "the one file wasn't read");
        let stray = ("tools/merge-net/quarantine/.gitkeep", "");
        assert_eq!(
            tests(&[OLD, NOTE, stray]),
            ["\"vm-old\""],
            "a folder with no test's file hid the one file"
        );
        assert!(
            tests(&[NOTE]).is_empty(),
            "a folder holding its note alone, the one file gone, didn't read as empty"
        );
        assert_eq!(
            on(&shown(&[]), "main"),
            "",
            "a main holding neither read as a list holding nothing"
        );
    }

    #[test]
    fn a_file_the_net_refuses_leaves_the_list_unread() {
        for refused in [
            ("tools/merge-net/quarantine/vm-b.json", "{"),
            ("tools/merge-net/quarantine/vm-b.json", "[]"),
            (
                "tools/merge-net/quarantine/vm-b.json",
                r#"[{"test": "vm-c"}]"#,
            ),
            (
                "tools/merge-net/quarantine/vm-b.json",
                r#"[{"test": "vm-b"}, {}]"#,
            ),
            ("tools/merge-net/quarantine/.json", r#"[{"test": ""}]"#),
            (
                "tools/merge-net/quarantine/.vm-b.json",
                r#"[{"test": ".vm-b"}]"#,
            ),
        ] {
            assert_eq!(
                on(&shown(&[OLD, NOTE, A, refused]), "main"),
                "",
                "{refused:?} was read rather than leaving the list unread"
            );
        }
    }
}
