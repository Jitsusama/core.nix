//! The title of a quest that keeps its documents home, read from its
//! README on this machine. A session on such a quest says the quest's id
//! in place of its title, since its presence is read on every machine
//! (the harness's `shownReadme`, from 2026-12-07), so its row read
//! "QEST-..." whatever its README said, and a retitle never showed
//! (XL4N3E's reading of a row of Joel's, 2026-12-12). This daemon runs on
//! the machine that keeps the README and serves the shell beside it
//! alone, so it reads the heading itself and no word of the quest leaves
//! home by it.
//!
//! The heading is read as the harness reads one (`headingOf`): past the
//! front matter, the first line that opens "# ", less the blanks round
//! what follows. A README with no such line, front matter that never
//! closes, an id that is no folder's name or no folder named leaves the
//! title as the presence says it.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock, PoisonError};
use std::time::SystemTime;

/// The folder the quests' own folders lie in, named once as the daemon
/// starts; none where the machine keeps no quests.
static QUESTS: OnceLock<PathBuf> = OnceLock::new();

/// Each heading as last read, by its quest's id, with when its README was
/// written: a title is asked for at every making, by every row, and the
/// file is read again only once it's written anew.
static READ: Mutex<BTreeMap<String, (SystemTime, Option<String>)>> = Mutex::new(BTreeMap::new());

/// How much of a README is read for its heading, which stands under its
/// front matter: one whose sessions' list ran past this would say none.
const MOST: u64 = 256 * 1024;

/// Names the folder the quests lie in. Only the first naming holds.
pub fn kept_in(quests: PathBuf) {
    let _ = QUESTS.set(quests);
}

/// The title to show for a quest whose presence says `title` and `id`:
/// where the two are one, the heading of its README here, where there is
/// one; else `title` as it's said.
pub fn titled<'a>(title: &'a str, id: &str) -> Cow<'a, str> {
    if title.is_empty() || title != id {
        return Cow::Borrowed(title);
    }
    QUESTS
        .get()
        .and_then(|quests| heading(quests, id))
        .map_or(Cow::Borrowed(title), Cow::Owned)
}

/// What a session says it works on, or nothing where that is its quest's
/// id alone, as one on a quest kept home says: a row under the quest's
/// title read its id as what it worked on.
pub fn works<'a>(works: &'a str, id: &str) -> &'a str {
    if works == id { "" } else { works }
}

/// The heading of the README of the quest `id` under `quests`, read again
/// only where the file was written since it was last read.
pub fn heading(quests: &Path, id: &str) -> Option<String> {
    // An id is a folder's name and nothing more: letters, digits and dashes, so none
    // a session says climbs out of the quests' folder or names a file elsewhere.
    if !id
        .bytes()
        .all(|letter| letter.is_ascii_alphanumeric() || letter == b'-')
    {
        return None;
    }
    let readme = quests.join(id).join("README.md");
    let written = std::fs::metadata(&readme).ok()?.modified().ok()?;
    let mut read = READ.lock().unwrap_or_else(PoisonError::into_inner);
    let key = readme.to_string_lossy().into_owned();
    if let Some((at, said)) = read.get(&key)
        && *at == written
    {
        return said.clone();
    }
    let mut text = Vec::new();
    File::open(&readme)
        .ok()?
        .take(MOST)
        .read_to_end(&mut text)
        .ok()?;
    let said = heading_of(&String::from_utf8_lossy(&text));
    read.insert(key, (written, said.clone()));
    said
}

/// A README's heading: past its front matter, where it opens with any,
/// the first line that opens "# " and says something.
fn heading_of(text: &str) -> Option<String> {
    let text = text.trim_start_matches('\u{feff}');
    let mut lines = text.lines().skip_while(|line| line.trim().is_empty());
    let first = lines.next()?;
    if first.trim_end() == "---" {
        lines.by_ref().find(|line| line.trim_end() == "---")?;
        return lines.find_map(headed);
    }
    headed(first).or_else(|| lines.find_map(headed))
}

/// What a line says after "# ", where it opens so and says something.
fn headed(line: &str) -> Option<String> {
    line.strip_prefix("# ")
        .map(str::trim)
        .filter(|said| !said.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use std::fs;

    use serde_json::json;

    use super::*;
    use crate::session::Session;

    /// A quests' folder holding `id`'s README saying `text`.
    fn quests(name: &str, id: &str, text: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!("kept-titles-{name}-{}", std::process::id()));
        fs::create_dir_all(root.join(id)).expect("the quest's folder is made");
        fs::write(root.join(id).join("README.md"), text).expect("its README is written");
        root
    }

    #[test]
    fn a_readmes_heading_is_read_past_its_front_matter() {
        // HBZALA's README as it lay at home on 2026-12-12: the heading on its
        // twenty-sixth line, under a session's block and the word that keeps it home.
        let text = "---\nid: QEST-1\nsessions:\n  - id: s-1\n    # not a heading\n\
                    documents: home\n---\n# Revoke the Login That Leaked?  \n\n## Summary\n# Later\n";
        let root = quests("past", "QEST-1", text);
        assert_eq!(
            heading(&root, "QEST-1").as_deref(),
            Some("Revoke the Login That Leaked?"),
            "the first heading past the front matter, a line inside it passed over"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_readme_with_no_heading_to_read_says_none() {
        let said: Vec<Option<String>> = [
            "---\nid: QEST-1\n# Never Closed\n",
            "---\nid: QEST-1\n---\n#No Space\n#  \n## Summary\n",
            "",
        ]
        .iter()
        .map(|text| heading_of(text))
        .collect();
        assert_eq!(
            said,
            [None, None, None],
            "front matter that never closes, no line opening as a heading does, and nothing"
        );
        assert_eq!(
            heading_of("\u{feff}\n# Plain\n").as_deref(),
            Some("Plain"),
            "one with no front matter says its first heading"
        );
    }

    #[test]
    fn an_id_that_is_no_folders_name_reads_no_file() {
        let root = quests("shape", "QEST-1", "# Reef\n");
        // Each names the README that is there, were it joined to the folder as it stands.
        let said = [
            heading(&root.join("QEST-1"), "../QEST-1"),
            heading(&root, "QEST-1/"),
            heading(&root, "./QEST-1"),
        ];
        assert_eq!(
            said,
            [None, None, None],
            "an id that climbs, ends in a slash or opens with a dot reads no file"
        );
        assert_eq!(
            heading(&root, "QEST-1").as_deref(),
            Some("Reef"),
            "its own id does"
        );
        assert_eq!(
            heading(&root, "QEST-2"),
            None,
            "one with no folder says none"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_readme_written_anew_is_read_again() {
        let root = quests("anew", "QEST-1", "# Reef\n");
        let first = heading(&root, "QEST-1");
        let readme = root.join("QEST-1").join("README.md");
        fs::write(&readme, "# Kelp\n").expect("its README is written again");
        let later = SystemTime::now() + std::time::Duration::from_secs(5);
        File::options()
            .write(true)
            .open(&readme)
            .and_then(|file| file.set_modified(later))
            .expect("its time is set past the first read's");
        assert_eq!(
            [first.as_deref(), heading(&root, "QEST-1").as_deref()],
            [Some("Reef"), Some("Kelp")],
            "the heading kept from the first read gives way once the file is written anew"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn only_a_title_that_is_its_quests_id_is_read_from_home() {
        assert_eq!(
            [
                titled("Reef", "QEST-1"),
                titled("", ""),
                titled("QEST-1", "QEST-1")
            ],
            ["Reef", "", "QEST-1"],
            "a title said is kept, none stays none, and with no folder named an id stays"
        );
        assert_eq!(
            [
                works("QEST-1", "QEST-1"),
                works("Reef: mends it", "QEST-1"),
                works("", "")
            ],
            ["", "Reef: mends it", ""],
            "what it works on is nothing where it is the quest's id alone"
        );
    }

    #[test]
    fn a_session_on_a_quest_kept_home_is_named_by_its_readme_here() {
        // The one case that names the folder, which holds for the whole run: its quest's
        // id is no other case's.
        let root = quests(
            "named",
            "QEST-KEPT-HOME",
            "---\ndocuments: home\n---\n# Mend the Reef\n",
        );
        kept_in(root.clone());
        let presence = |title: &str| {
            json!({"id": "s-1", "presence": {"addresses": ["SKIFF1"], "worksOn": title,
                "questInfo": {"id": "QEST-KEPT-HOME", "title": title}}})
        };
        let (kept, plain) = (presence("QEST-KEPT-HOME"), presence("Chart the Kelp"));
        assert_eq!(
            [
                Session(&kept).named().0,
                Session(&kept).quest_title().into_owned(),
                Session(&plain).named().0,
            ],
            ["Mend the Reef", "Mend the Reef", "Chart the Kelp"],
            "a title said as its quest's id is read from the README; one said in words is kept"
        );
        let _ = fs::remove_dir_all(root);
    }
}
