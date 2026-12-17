//! A look at a file on another machine, opened whole where Joel is.
//! A room's look carries only the start of a long file and nothing
//! of a picture, and its path names nothing on his laptop. The
//! node's share brings a quest's folder home, though, so where the
//! file is in its quest's folder a copy of it lies on every machine
//! the quest is on, and the look says which: the quest, where
//! within its folder, and the sum of the bytes (`copy` of a want's
//! look and of a presence's, as the harness says them). His
//! launcher opens such a look by copying the file out through
//! `look-whole` (modules/looks) and opening the copy, and the
//! portal does the same, by the same program, so a file opens by
//! one rule whichever lists it (Joel, 2026-12-11: "any machine that
//! i can control from should get a copy of these files and properly
//! wire them in so I can access them from my local look list").
//!
//! What a look says is a session's word. Each part is held to its
//! shape here before `look-whole` is handed it, which trusts none
//! of it all the same: it takes the file only where no part of its
//! path is a link, a plain file of at most 5 MiB, and only where
//! the bytes it copied are the ones the sum names. The copy is put
//! in the login's runtime folder, his alone, under the sum and the
//! file's own ending, and is held to that ending as a file on this
//! machine is (here.rs) before the opener is handed it.
//!
//! A short file's look names no copy: its want carries every word
//! of it instead, which the launcher writes out and opens. The
//! portal showed those beside its list and opened nothing (two
//! rooms' looks at his home, 2026-12-12), so where a want's words
//! are the whole file it writes them into the same folder, under
//! their own sum and the file's ending, and holds that file to its
//! ending as it holds a copy. A named copy still goes first, and
//! a look that has both opens by its words where no copy is made
//! (either.rs).

use std::fs::{self, DirBuilder, OpenOptions};
use std::io::Write;
use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use serde_json::Value;

use super::{Look, here};
use crate::crossing::sum::sha256;
use crate::journal::unseen;
use crate::shell::{self, Unanswered};

mod either;
pub mod told;

pub use either::Made;

/// A look's whole file, by how it is had on this machine.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Whole {
    /// A copy of it that a quest's folder holds here.
    Copy(Kept),
    /// Its words, which its want carried to their end.
    Words(Carried),
    /// A copy of it, or else those words where no copy is made.
    Either(Kept, Carried),
}

/// The copy of a file a look names: the quest whose folder holds
/// it, where within that folder, and the sha256 of its bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Kept {
    pub quest: String,
    pub path: String,
    pub sum: String,
}

/// Every word of a file as its look's want carried them, and how
/// the name they are written under ends: as the file's own does
/// where that names words to read, and as plain text's elsewhere.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Carried {
    pub ending: String,
    pub words: String,
}

/// What every why of words that didn't open ends by: where they
/// are read all the same.
const BESIDE: &str = "they are whole beside the list";

/// How a look's whole file is had here: by the copy it names, by
/// its want's words where those are the file to its end, or by
/// the one or else the other where it has both. None for a look
/// that names no copy and carries only a start, or nothing.
pub fn had(look: &Look) -> Option<Whole> {
    let carried = look.text.clone().filter(|_| !look.cut).map(|words| {
        // A name that ends as a picture's does says nothing of
        // words: they are written as plain text.
        let reads = here::marks(&look.target).is_some_and(<[_]>::is_empty);
        let said = Path::new(&look.target).extension();
        let said = said.and_then(|ending| ending.to_str()).filter(|_| reads);
        let ending = said.map_or_else(|| "txt".to_owned(), str::to_ascii_lowercase);
        Carried { ending, words }
    });
    match (look.whole.clone(), carried) {
        (Some(kept), Some(carried)) => Some(Whole::Either(kept, carried)),
        (Some(kept), None) => Some(Whole::Copy(kept)),
        (None, carried) => carried.map(Whole::Words),
    }
}

/// The longest path within a quest's folder the harness names.
const PATH_MOST: usize = 2_000;

/// How long the copy may take, in seconds: a folder whose store
/// has stopped answering is given up on, as the launcher gives up
/// on one. `look-whole` bounds no time of its own, so it is run
/// under `timeout`, as the launcher runs it: that ends the script
/// with all it started, where ending the script alone would leave
/// what it runs reading on, and lets it take its half copy away.
const PATIENCE: &str = "20";

/// How long the portal itself waits on `timeout`, which ends by
/// its own clock well inside this: a backstop, never the bound.
const BACKSTOP: Duration = Duration::from_secs(30);

/// Whether `quest` is a quest's id as the harness mints one: six
/// capitals and figures, alone or after `QEST-` and a date.
fn minted(quest: &str) -> bool {
    fn dated(rest: &str) -> Option<&str> {
        let (date, short) = rest.split_at_checked(9)?;
        let figures = date.bytes().take(8).all(|figure| figure.is_ascii_digit());
        (figures && date.ends_with('-')).then_some(short)
    }
    let long = quest
        .strip_prefix("QEST-")
        .or_else(|| quest.strip_prefix("HYPH-"));
    let short = match long {
        Some(rest) => dated(rest),
        None => Some(quest),
    };
    short.is_some_and(|short| {
        let plain = |letter: u8| letter.is_ascii_digit() || letter.is_ascii_uppercase();
        short.len() == 6 && short.bytes().all(plain)
    })
}

/// Whether `part` is one step of a path within a folder: a name,
/// never empty, a step up or in place, nor holding a backslash or
/// a letter that draws nothing.
fn step(part: &str) -> bool {
    !matches!(part, "" | "." | "..") && !part.contains('\\') && !part.chars().any(unseen)
}

/// The whole file a look's `copy` names, where each part of it is
/// in shape and the file is one the opener is handed by its name
/// (here.rs): none for anything else, which opens nothing.
pub(super) fn named(copy: &Value) -> Option<Kept> {
    let part = |named: &str| copy[named].as_str();
    let (quest, path, sum) = (part("quest")?, part("path")?, part("sha256")?);
    let hex = |letter: u8| letter.is_ascii_digit() || (b'a'..=b'f').contains(&letter);
    let summed = sum.len() == 64 && sum.bytes().all(hex);
    let within = path.chars().count() <= PATH_MOST && path.split('/').all(step);
    let shaped = minted(quest) && summed && within && here::marks(path).is_some();
    shaped.then(|| Kept {
        quest: quest.to_owned(),
        path: path.to_owned(),
        sum: sum.to_owned(),
    })
}

/// Where a whole file is copied from and to on this machine: the
/// folder that holds each quest's folder, as the harness keeps
/// them, and a folder of the portal's own for the copies.
#[derive(Debug, PartialEq, Eq)]
pub struct Folders {
    quests: PathBuf,
    copies: PathBuf,
}

impl Folders {
    /// The two as the login's variables name them, `set` saying
    /// what one is set to: the quests under the account's data
    /// folder, where the launcher reads them, and the copies in the
    /// login's runtime folder, which is his alone and gone at his
    /// logout. None where no runtime folder is named, as on a Mac.
    pub fn of(set: impl Fn(&str) -> Option<String>) -> Option<Self> {
        let named = |name: &str| set(name).filter(|folder| !folder.is_empty());
        let data = named("XDG_DATA_HOME").map(PathBuf::from);
        let data = data.or_else(|| Some(Path::new(&named("HOME")?).join(".local/share")))?;
        let runtime = PathBuf::from(named("XDG_RUNTIME_DIR")?);
        Some(Self {
            quests: data.join("pi/agentic-harness.pi/quest-workflow/quests"),
            copies: runtime.join("portal/looks"),
        })
    }
}

/// What is said of a copy that took too long.
const LATE: &str = "its copy took too long and was ended";

/// What is said of a file `look-whole` wouldn't copy for either of
/// the two reasons it ends alike for, where it said neither.
const EITHER: &str = "it is past 5 MiB, or its bytes aren't the ones the look named";

/// Which of the two reasons `look-whole` ends alike for it met, by
/// what it `said` of the one beside how it ended: a file too big
/// is his to do nothing about, and one of other bytes is either
/// written again since its look was raised, whose session raises
/// it anew, or not shared here yet, which comes by itself. He
/// pressed `g x` on a look whose file had been written again
/// (2026-12-12) and the line said both, so told him neither. No
/// word of what it said reaches the line: it only chooses between
/// words kept here, and where it said neither both are said, as
/// before.
fn unsummed(said: &[u8]) -> &'static str {
    let said = String::from_utf8_lossy(said);
    if said.contains("is past 5 MiB") {
        "it is past 5 MiB, the most a look's file may be"
    } else if said.contains("bytes aren't the ones") {
        "its bytes here aren't the look's: written again since, or not shared yet"
    } else {
        EITHER
    }
}

/// Why `look-whole` left a file uncopied, by how it ended (its
/// help) or how `timeout` ended for it, in the words his
/// launcher's journal says, and `said` telling apart the two it
/// ends alike for.
fn uncopied(ended: Option<i32>, said: &[u8]) -> String {
    let why = match ended {
        Some(66) => "it isn't in the hypha's folder here yet",
        Some(77) => "a part of its path is a link, or it is no plain file",
        Some(65) => unsummed(said),
        Some(1) => "its copy couldn't be written",
        Some(64) => "the copier was asked wrongly",
        Some(124) => LATE,
        Some(126 | 127) => "look-whole couldn't be run here",
        Some(code) => return format!("the copier ended with {code}"),
        None => "the copier was ended by a signal",
    };
    why.to_owned()
}

/// Why nothing was made of a look's whole file, in words for the
/// line, and how the copier ended where it ran to an end of its
/// own or was ended for taking too long, as `timeout` says that:
/// what its session is told is chosen by that (told.rs).
#[derive(Debug, PartialEq, Eq)]
pub struct Short {
    pub why: String,
    pub ended: Option<i32>,
}

impl From<String> for Short {
    fn from(why: String) -> Self {
        let ended = None;
        Self { why, ended }
    }
}

/// Copies the whole file a look names out of its quest's folder on
/// this machine, or writes out the words its want carried, and
/// gives the path of what it made, for the opener.
///
/// # Errors
///
/// Why nothing was made: no runtime folder here, `look-whole` not
/// on the path, how it ended, words that couldn't be written, or a
/// file that isn't what its name's end says.
pub fn fetched(whole: &Whole) -> Result<Made, Short> {
    let folders = Folders::of(|name| std::env::var(name).ok());
    let unnamed = || "no runtime folder is named here to copy it into".to_owned();
    let folders = folders.ok_or_else(unnamed)?;
    match whole {
        Whole::Copy(kept) => copied(bounded(), &folders, kept, BACKSTOP).map(Made::from),
        Whole::Words(carried) => Ok(written(&folders, carried)?.into()),
        Whole::Either(kept, carried) => {
            let copied = copied(bounded(), &folders, kept, BACKSTOP);
            either::or_words(copied, &folders, carried)
        }
    }
}

/// Makes the folder the copies go in, his alone, and gives it.
fn made(folders: &Folders) -> Result<&Path, String> {
    let mut made = DirBuilder::new();
    let made = made.recursive(true).mode(0o700).create(&folders.copies);
    made.map_err(|why| format!("no folder to copy it into: {why}"))?;
    // A folder that stood there already is taken as made, and a
    // link laid in its place would have the copy written wherever
    // it leads: each of the two the portal makes is looked at
    // without being followed.
    let own = |folder: &Path| fs::symlink_metadata(folder).is_ok_and(|is| is.is_dir());
    if !(own(&folders.copies) && folders.copies.parent().is_some_and(own)) {
        let linked = "the folder to copy it into is a link, and none of the ostiole's";
        return Err(linked.to_owned());
    }
    Ok(&folders.copies)
}

/// Writes the words a look's want carried into the copies' folder,
/// under their sum and their ending, and gives that file's path
/// once it is held to its ending as a copy is. They are written
/// under a name of this portal's own first, which no link is
/// followed for and only he reads, so what opens the file never
/// reads half of it.
fn written(folders: &Folders, carried: &Carried) -> Result<String, String> {
    let copies = made(folders)?;
    let words = carried.words.as_bytes();
    let named = format!("{}.{}", sha256(words), carried.ending);
    let part = copies.join(format!(".{named}.{}", std::process::id()));
    let place = copies.join(named);
    let unwritten =
        |why: std::io::Error| format!("its words couldn't be written here ({why}): {BESIDE}");
    // One a portal that was ended left would refuse this one.
    let _ = fs::remove_file(&part);
    let mut new = OpenOptions::new();
    let new = new.write(true).create_new(true).mode(0o600).open(&part);
    let mut file = new.map_err(unwritten)?;
    let laid = file.write_all(words);
    if let Err(why) = laid.and_then(|()| fs::rename(&part, &place)) {
        let _ = fs::remove_file(&part);
        return Err(unwritten(why));
    }
    let copy = place.to_string_lossy().into_owned();
    if here::holds(&copy) {
        return Ok(copy);
    }
    // Words that begin as a script or a page does are handed to
    // no desktop, whatever they are named, and aren't left here.
    let _ = fs::remove_file(&place);
    Err(format!(
        "its words wouldn't open as words to read: {BESIDE}"
    ))
}

/// `look-whole` under `timeout`, as the launcher runs it.
fn bounded() -> Command {
    let mut copier = Command::new("timeout");
    copier.args([PATIENCE, "look-whole"]);
    copier
}

/// Runs `copier` with the five words `look-whole` takes after it,
/// given `within` to end, and holds the copy to its name's end as
/// a file here is held.
fn copied(
    mut copier: Command,
    folders: &Folders,
    whole: &Kept,
    within: Duration,
) -> Result<String, Short> {
    let into = made(folders)?;
    let ending = Path::new(&whole.path).extension();
    let ending = ending.and_then(|ending| ending.to_str()).unwrap_or("");
    let named = format!("{}.{}", whole.sum, ending.to_ascii_lowercase());
    let copy = into.join(named);
    copier.arg(&folders.quests);
    copier
        .args([&whole.quest, &whole.path, &whole.sum])
        .arg(&copy);
    let said = match shell::answered(copier, within) {
        Ok(said) => said,
        Err(Unanswered::Late) => {
            let (why, ended) = (LATE.to_owned(), Some(told::LATE));
            return Err(Short { why, ended });
        }
        Err(Unanswered::Unrun(why)) => {
            return Err(format!("the copier couldn't be run: {why}").into());
        }
    };
    let ended = said.status.code();
    if ended != Some(0) {
        let why = uncopied(ended, &said.stderr);
        return Err(Short { why, ended });
    }
    let copy = copy.to_string_lossy().into_owned();
    let held = here::holds(&copy);
    let unheld = || "its copy is no words or picture, as its name says it is".to_owned();
    Ok(held.then_some(copy).ok_or_else(unheld)?)
}

#[cfg(test)]
mod tests {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;

    use serde_json::json;

    use super::*;
    use crate::wrote::Folder;

    const SUM: &str = "9f86d081884c7d659a2feaa0c55ad015a3bf4f1b2b0b822cd15d6c15b0f00a08";

    fn copy(quest: &str, path: &str, sum: &str) -> Value {
        json!({"quest": quest, "path": path, "sha256": sum})
    }

    #[test]
    fn a_copy_is_named_only_where_each_part_of_it_is_in_shape() {
        let named = |quest: &str, path: &str, sum: &str| named(&copy(quest, path, sum)).is_some();
        assert!(named("U30BT9", "attachments/plan.md", SUM), "a short id");
        assert!(named("QEST-20261205-U30BT9", "a.PNG", SUM), "a long id");
        for quest in [
            "",
            "u30bt9",
            "U30BT",
            "U30BT9X",
            "QEST-2026125-U30BT9",
            "..",
        ] {
            assert!(!named(quest, "plan.md", SUM), "the quest {quest:?}");
        }
        assert!(!named("QEST-20261205/U30BT9", "plan.md", SUM), "a way out");
        for sum in ["", &SUM[1..], &SUM.to_uppercase(), &format!("{SUM}0")] {
            assert!(!named("U30BT9", "plan.md", sum), "the sum {sum:?}");
        }
        let long = format!("{}.md", "a".repeat(PATH_MOST));
        let turned = "plan\u{202e}dm.md";
        for path in ["", "/plan.md", "a//plan.md", "../plan.md", "a/./plan.md"] {
            assert!(!named("U30BT9", path, SUM), "the path {path:?}");
        }
        for path in ["a\\plan.md", turned, long.as_str(), "plan.sh", "plan"] {
            assert!(!named("U30BT9", path, SUM), "the path {path:?}");
        }
        // A part that is no text, or missing, names nothing.
        let odd = json!({"quest": "U30BT9", "path": 7, "sha256": SUM});
        assert_eq!(super::named(&odd), None, "a path that is a number");
        assert_eq!(super::named(&json!(null)), None, "no copy at all");
    }

    #[test]
    fn a_look_names_its_whole_file_by_its_want_s_copy_or_its_presence_s() {
        let far = "/work/quests/U30BT9/attachments/plan.md";
        let copy = copy("U30BT9", "attachments/plan.md", SUM);
        let bare = json!({"title": "The plan", "kind": "file", "target": far});
        let given = json!({"title": "The plan", "kind": "file", "target": far, "copy": copy});
        let stood = json!({"id": "L1", "title": "The plan", "kind": "file", "target": far,
            "copy": copy});
        let wanting = |look: &Value, stands: Value| {
            json!({"key": "session:s1", "presence": {"looks": stands},
                "wants": {"since": "2026-12-08T11:00:00Z", "ask": {"look": look}}})
        };
        let whole = |session: Value| {
            let mut looks = super::super::among(&[session], 1_796_731_200, |_| None);
            assert_eq!(looks.len(), 1, "one look: {looks:?}");
            looks.remove(0).whole
        };
        let named = named(&copy);
        assert!(named.is_some(), "a copy in shape");
        assert_eq!(whole(wanting(&given, json!([]))), named, "its want's");
        let said = wanting(&bare, json!([stood]));
        assert_eq!(whole(said), named, "its presence's, under its want");
        let alone = json!({"key": "session:s1", "presence": {"looks": [stood]}});
        assert_eq!(whole(alone), named, "its presence's alone");
        assert_eq!(whole(wanting(&bare, json!([]))), None, "no copy named");
    }

    #[test]
    fn the_folders_are_the_account_s_data_and_the_login_s_runtime() {
        let of = |set: &[(&str, &str)]| {
            Folders::of(|name| {
                let held = set.iter().find(|(held, _)| *held == name);
                held.map(|(_, value)| (*value).to_owned())
            })
        };
        let quests = "pi/agentic-harness.pi/quest-workflow/quests";
        let home = [
            ("HOME", "/home/joel"),
            ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ];
        let folders = of(&home).expect("a login's folders");
        let data = Path::new("/home/joel/.local/share");
        assert_eq!(folders.quests, data.join(quests));
        assert_eq!(folders.copies, Path::new("/run/user/1000/portal/looks"));
        let told = [
            ("HOME", "/home/joel"),
            ("XDG_DATA_HOME", "/data"),
            ("XDG_RUNTIME_DIR", "/run/user/1000"),
        ];
        let folders = of(&told).expect("a login's folders");
        assert_eq!(folders.quests, Path::new("/data").join(quests));
        // One set to nothing names nothing.
        let unset = [("HOME", "/home/joel"), ("XDG_RUNTIME_DIR", "")];
        assert_eq!(of(&unset), None, "a runtime folder set to nothing");
        assert_eq!(of(&[("XDG_RUNTIME_DIR", "/run/user/1000")]), None);
    }

    /// A shell standing in for `look-whole`: it writes its five
    /// words to the file beside the copies and then does `does`,
    /// with the place of the copy as `$5`.
    fn copier(folder: &Folder, does: &str) -> Command {
        let mut shell = Command::new("sh");
        let asked = folder.0.join("asked");
        let script = format!("printf '%s\\n' \"$@\" > \"$ASKED\"; {does}");
        shell.args(["-c", &script, "sh"]).env("ASKED", asked);
        shell
    }

    fn folders(folder: &Folder) -> Folders {
        Folders {
            quests: folder.0.join("quests"),
            copies: folder.0.join("portal/looks"),
        }
    }

    fn whole(path: &str) -> Kept {
        named(&copy("U30BT9", path, SUM)).expect("a copy in shape")
    }

    /// The one look of a session on another machine whose want
    /// points at the file `target` and carries `given` of it, with
    /// `copy` beside where that is one.
    fn wanted(target: &str, given: &Value, copy: &Value) -> Look {
        let mut look = json!({"title": "The plan", "kind": "file", "target": target});
        for (named, value) in given.as_object().into_iter().flatten() {
            look[named] = value.clone();
        }
        if !copy.is_null() {
            look["copy"] = copy.clone();
        }
        let session = json!({"key": "session:s1", "here": false,
            "wants": {"since": "2026-12-08T11:00:00Z", "ask": {"look": look}}});
        let mut looks = super::super::among(&[session], 1_796_731_200, |_| None);
        assert_eq!(looks.len(), 1, "one look: {looks:?}");
        looks.remove(0)
    }

    #[test]
    fn a_file_is_had_by_its_copy_or_else_by_words_carried_to_their_end() {
        let words = |ending: &str| {
            Some(Whole::Words(Carried {
                ending: ending.to_owned(),
                words: "# The plan\n".to_owned(),
            }))
        };
        let all = json!({"text": "# The plan\n"});
        let none = json!(null);
        let of = |target: &str, given: &Value| had(&wanted(target, given, &none));
        assert_eq!(of("/work/plan.md", &all), words("md"), "its own ending");
        assert_eq!(of("/work/Plan.MD", &all), words("md"), "in small letters");
        assert_eq!(of("/work/build.log", &all), words("log"), "a log's");
        // A name that says nothing of words, or says a picture,
        // has its words written as plain text.
        for target in ["/work/plan", "/work/plan.sh", "/work/plan.png", "/work/.md"] {
            assert_eq!(of(target, &all), words("txt"), "{target}");
        }
        // Only a start, or no words at all, is no whole file.
        let start = json!({"text": "# The plan\n", "cut": true});
        assert_eq!(of("/work/plan.md", &start), None, "cut at its end");
        // A copy it names goes first, and alone where its words
        // are cut; whole words stand behind it.
        let copy = copy("U30BT9", "attachments/plan.md", SUM);
        let kept = named(&copy).expect("a copy in shape");
        let look = wanted("/work/plan.md", &start, &copy);
        assert_eq!(had(&look), Some(Whole::Copy(kept.clone())), "its copy");
        let look = wanted("/work/plan.md", &all, &copy);
        let carried = Carried {
            ending: "md".to_owned(),
            words: "# The plan\n".to_owned(),
        };
        let both = Some(Whole::Either(kept, carried));
        assert_eq!(had(&look), both, "both");
        // A presence's look carries no words: only a copy has it.
        let stood = json!({"id": "L1", "title": "The plan", "kind": "file",
            "target": "/work/plan.md"});
        let alone = json!({"key": "session:s1", "presence": {"looks": [stood.clone()]}});
        let looks = super::super::among(&[alone], 1_796_731_200, |_| None);
        assert_eq!(had(&looks[0]), None, "a presence's, with no copy");
        // As a session says its own look: the want carries every
        // word and names no copy, and its presence names the copy.
        let mut stood = stood;
        stood["copy"] = copy;
        let want = json!({"title": "The plan", "kind": "file",
            "target": "/work/plan.md", "text": "# The plan\n"});
        let said = json!({"key": "session:s1", "here": false,
            "wants": {"since": "2026-12-08T11:00:00Z", "ask": {"look": want}},
            "presence": {"looks": [stood]}});
        let looks = super::super::among(&[said], 1_796_731_200, |_| None);
        assert_eq!(looks.len(), 1, "one look: {looks:?}");
        assert_eq!(had(&looks[0]), both, "a want's words, a presence's copy");
    }

    #[test]
    fn carried_words_are_written_under_their_sum_and_held_to_words() {
        let folder = Folder::of("looks-whole-written");
        let at = folders(&folder);
        let carried = |ending: &str, words: &str| Carried {
            ending: ending.to_owned(),
            words: words.to_owned(),
        };
        // The sum is the one `sha256sum` says of the same bytes.
        let sum = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        let copy = at.copies.join(format!("{sum}.md"));
        let wrote = written(&at, &carried("md", "hello"));
        assert_eq!(wrote.as_deref(), Ok(&*copy.to_string_lossy()));
        assert_eq!(fs::read_to_string(&copy).ok().as_deref(), Some("hello"));
        let mode = fs::metadata(&copy).map(|is| is.permissions().mode() & 0o777);
        assert_eq!(mode.ok(), Some(0o600), "his alone to read");
        // Written again, the same words are the same file, and
        // nothing but it is left in the folder.
        let again = written(&at, &carried("md", "hello"));
        assert_eq!(again, wrote, "the same words, opened twice");
        let left = fs::read_dir(&at.copies).map(Iterator::count);
        assert_eq!(left.ok(), Some(1), "what was written and nothing more");
        // Words a desktop would run or lay out as a page are
        // handed to none, and their file is taken away again.
        let no_words = format!("its words wouldn't open as words to read: {BESIDE}");
        for runs in ["#!/bin/sh\nrm -rf ~\n", "<html>", "a\0b"] {
            let refused = written(&at, &carried("txt", runs));
            assert_eq!(refused, Err(no_words.clone()), "{runs:?}");
        }
        let left = fs::read_dir(&at.copies).map(Iterator::count);
        assert_eq!(left.ok(), Some(1), "a refused file was left");
        // A folder that stands where the file goes is said, with
        // where the words are read all the same.
        let stands = at.copies.join(format!("{sum}.txt"));
        fs::create_dir(&stands).expect("a folder is made");
        let unlaid = written(&at, &carried("txt", "hello"));
        let unlaid = unlaid.expect_err("words were written over a folder");
        let opens = unlaid.starts_with("its words couldn't be written here (");
        assert!(
            opens && unlaid.ends_with(&format!("): {BESIDE}")),
            "{unlaid}"
        );
        let left = fs::read_dir(&at.copies).map(Iterator::count);
        assert_eq!(left.ok(), Some(2), "a half-written file was left");
    }

    #[test]
    fn words_are_never_written_through_a_link_where_the_copies_go() {
        let folder = Folder::of("looks-whole-written-linked");
        let at = folders(&folder);
        let elsewhere = folder.0.join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder is made");
        fs::create_dir_all(folder.0.join("portal")).expect("a folder is made");
        std::os::unix::fs::symlink(&elsewhere, &at.copies).expect("a link is laid");
        let carried = Carried {
            ending: "md".to_owned(),
            words: "hello".to_owned(),
        };
        let linked = "the folder to copy it into is a link, and none of the ostiole's";
        assert_eq!(written(&at, &carried), Err(linked.to_owned()));
        let left = fs::read_dir(&elsewhere).map(Iterator::count);
        assert_eq!(left.ok(), Some(0), "words were written through a link");
    }

    #[test]
    fn a_whole_file_is_copied_by_five_words_and_held_to_what_its_name_says() {
        let folder = Folder::of("looks-whole-copied");
        let minute = Duration::from_secs(60);
        let at = folders(&folder);
        let copy = at.copies.join(format!("{SUM}.md"));
        let writes = copier(&folder, "printf 'The plan, whole.\\n' > \"$5\"");
        let copied_to = copied(writes, &at, &whole("notes/Plan.MD"), minute);
        assert_eq!(copied_to.as_deref(), Ok(&*copy.to_string_lossy()));
        let asked = fs::read_to_string(folder.0.join("asked")).expect("what it was asked");
        let quests = at.quests.to_string_lossy().into_owned();
        let words = [
            &quests,
            "U30BT9",
            "notes/Plan.MD",
            SUM,
            &*copy.to_string_lossy(),
        ];
        assert_eq!(asked.lines().collect::<Vec<_>>(), words);
        // A copy that is a script, whatever it is named, opens
        // nothing, and neither does one that was never written.
        let runs = copier(&folder, "printf '#!/bin/sh\\n' > \"$5\"");
        let script = copied(runs, &at, &whole("plan.md"), minute);
        let no_words = "its copy is no words or picture, as its name says it is";
        assert_eq!(script, Err(no_words.to_owned().into()));
        let nothing = copied(
            copier(&folder, "rm -f \"$5\""),
            &at,
            &whole("plan.md"),
            minute,
        );
        assert_eq!(nothing, Err(no_words.to_owned().into()));
    }

    #[test]
    fn a_link_where_the_copies_go_is_never_copied_through() {
        let folder = Folder::of("looks-whole-linked");
        let at = folders(&folder);
        let minute = Duration::from_secs(60);
        let elsewhere = folder.0.join("elsewhere");
        fs::create_dir_all(&elsewhere).expect("a folder is made");
        let linked = "the folder to copy it into is a link, and none of the ostiole's";
        let writes = "printf 'The plan, whole.\\n' > \"$5\"";
        // The folder of copies itself, laid as a link beforehand.
        let portal = folder.0.join("portal");
        fs::create_dir_all(&portal).expect("a folder is made");
        std::os::unix::fs::symlink(&elsewhere, &at.copies).expect("a link is laid");
        let through = copied(copier(&folder, writes), &at, &whole("plan.md"), minute);
        assert_eq!(through, Err(linked.to_owned().into()), "the copies' folder");
        // And the one that holds it, the copies' folder real behind.
        fs::remove_file(&at.copies).expect("the link is taken away");
        fs::remove_dir(&portal).expect("the folder is taken away");
        fs::create_dir_all(elsewhere.join("looks")).expect("a folder is made");
        std::os::unix::fs::symlink(&elsewhere, &portal).expect("a link is laid");
        let through = copied(copier(&folder, writes), &at, &whole("plan.md"), minute);
        assert_eq!(through, Err(linked.to_owned().into()), "the folder over it");
        // Nothing was run either time, and nothing written.
        assert!(!folder.0.join("asked").exists(), "the copier was run");
        let left = fs::read_dir(elsewhere.join("looks")).map(Iterator::count);
        assert_eq!(left.ok(), Some(0), "a copy was written through a link");
    }

    #[test]
    fn a_copy_that_fails_says_why_by_how_the_copier_ended() {
        let folder = Folder::of("looks-whole-failed");
        let at = folders(&folder);
        let minute = Duration::from_secs(60);
        let ended = |does: &str| copied(copier(&folder, does), &at, &whole("plan.md"), minute);
        let said = [
            ("exit 66", "it isn't in the hypha's folder here yet"),
            (
                "exit 77",
                "a part of its path is a link, or it is no plain file",
            ),
            (
                "exit 65",
                "it is past 5 MiB, or its bytes aren't the ones the look named",
            ),
            // Which of the two it was is told by what the copier
            // said, in its own two lines, and by nothing else it
            // says or however else it ends.
            (
                "echo 'look-whole: the file is past 5 MiB, the most a look' >&2; exit 65",
                "it is past 5 MiB, the most a look's file may be",
            ),
            (
                "printf 'look-whole: the file%s\\n  this same call works' \
                 \"'s bytes aren't the ones its look named\" >&2; exit 65",
                "its bytes here aren't the look's: written again since, or not shared yet",
            ),
            (
                "echo 'look-whole: the copy is odd' >&2; exit 65",
                "it is past 5 MiB, or its bytes aren't the ones the look named",
            ),
            (
                "echo 'the file is past 5 MiB' >&2; exit 1",
                "its copy couldn't be written",
            ),
            ("exit 1", "its copy couldn't be written"),
            ("exit 64", "the copier was asked wrongly"),
            ("exit 3", "the copier ended with 3"),
            ("exit 124", "its copy took too long and was ended"),
            ("exit 126", "look-whole couldn't be run here"),
            ("exit 127", "look-whole couldn't be run here"),
            ("kill -9 $$", "the copier was ended by a signal"),
        ];
        // And how it ended is kept beside why, a signal's as none.
        for (does, why) in said {
            let short = ended(does).expect_err("a copier that failed made a copy");
            assert_eq!(short.why, why, "{does}");
            let code = does
                .rsplit("exit ")
                .next()
                .and_then(|code| code.parse().ok());
            assert_eq!(short.ended, code, "how it ended: {does}");
        }
        // The copier is the launcher's, under the launcher's bound.
        let run = bounded();
        let words: Vec<_> = run.get_args().collect();
        assert_eq!(run.get_program(), "timeout", "what bounds it");
        assert_eq!(words, ["20", "look-whole"], "its bound and the copier");
        // One that never ends is ended, and one that isn't there said.
        let brief = Duration::from_millis(200);
        let hangs = copied(copier(&folder, "sleep 60"), &at, &whole("plan.md"), brief);
        let late = Short {
            why: "its copy took too long and was ended".to_owned(),
            ended: Some(124),
        };
        assert_eq!(hangs, Err(late), "one ended for taking too long");
        let absent = Command::new("no-such-program-as-this");
        let unrun = copied(absent, &at, &whole("plan.md"), minute);
        let unrun = unrun.expect_err("a program that isn't there ran");
        let why = "the copier couldn't be run: ";
        assert!(
            unrun.why.starts_with(why) && unrun.ended.is_none(),
            "{unrun:?}"
        );
    }
}
