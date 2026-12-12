//! A realm's kit on one machine, as a node says it of its own and
//! hears it of another's: what it holds, and how its folder is read.

use std::path::Path;

use serde::{Deserialize, Serialize};

/// A realm's kit on one machine: a folder whose `bin` holds the tools
/// every machine in the realm is to have.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Kit {
    /// Where it is, with any link it was given through resolved as its node
    /// checked it, so a Nix profile's link names the store path it was then,
    /// which names its version: two machines with the same path have the
    /// same tools. Where it is refused, the folder as it was given.
    pub path: String,
    /// The name of each tool in its `bin`, in order as this node lists
    /// them, though a record read from another may not be. None where it
    /// is refused.
    pub tools: Vec<String>,
    /// Why its node leaves it off the path of all it starts, where it does: its path is
    /// then the folder as given, and it names no tools, so a node too old
    /// to read why still finds none in it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<String>,
    /// When it was made, in seconds since 1970 began, as whoever built
    /// it laid in the file `made` at its root, and none where it says
    /// nothing of it. It is what tells a kit of older sources from a
    /// newer one whenever each was heard, and it is its builder's word:
    /// what weighs it bounds it. Heard from another node, a word that
    /// counts no such seconds is none, so a node that says it another
    /// way costs its machine's record only this.
    #[serde(
        default,
        deserialize_with = "Kit::made_heard",
        skip_serializing_if = "Option::is_none"
    )]
    pub made: Option<i64>,
}

impl Kit {
    /// The longest first line of the file `made` at a kit's root that
    /// says anything, in bytes, a count of seconds being far shorter.
    /// One byte more than this is read, so a longer line is known for
    /// one and never taken for the shorter count its start would be.
    const MADE_READ: usize = 64;

    /// When the kit at `root` says it was made: the first line of its
    /// file `made`, where that is digits alone, no longer than
    /// [`Self::MADE_READ`], counting more than no seconds, and none
    /// otherwise. Only a plain file is opened, since a pipe laid there
    /// would hold its reader until something wrote.
    fn made_at(root: &Path) -> Option<i64> {
        use std::io::Read as _;
        let file = root.join("made");
        if !std::fs::metadata(&file).ok()?.is_file() {
            return None;
        }
        let mut said = String::new();
        std::fs::File::open(file)
            .ok()?
            .take(Self::MADE_READ as u64 + 1)
            .read_to_string(&mut said)
            .ok()?;
        let line = said.split('\n').next()?;
        if line.is_empty()
            || line.len() > Self::MADE_READ
            || !line.bytes().all(|byte| byte.is_ascii_digit())
        {
            return None;
        }
        line.parse().ok().filter(|made| *made > 0)
    }

    /// When a kit heard says it was made, none where what was said
    /// counts no seconds more than none.
    fn made_heard<'de, D: serde::Deserializer<'de>>(said: D) -> Result<Option<i64>, D::Error> {
        let said = serde_json::Value::deserialize(said)?;
        Ok(said.as_i64().filter(|made| *made > 0))
    }

    /// Whether it holds the tool `name`.
    #[must_use]
    pub fn holds(&self, name: &str) -> bool {
        self.tools.iter().any(|tool| tool == name)
    }
}

/// The kit in `folder`, its tools listed from its `bin`, or unknown where
/// they can't be: a kit whose tools are unknown would meet no need for
/// one, so it is none rather than one with no tools.
#[must_use]
pub fn kit(folder: &Path) -> Option<Kit> {
    // Resolved before it is listed, so a profile switched between the two
    // can't pair one generation's path with another's tools.
    let path = std::fs::canonicalize(folder).ok()?;
    let mut tools: Vec<String> = std::fs::read_dir(path.join("bin"))
        .ok()?
        .filter_map(Result::ok)
        .filter_map(|tool| tool.file_name().into_string().ok())
        // A start-up file's dotted names are no tools a need could name.
        .filter(|tool| !tool.starts_with('.'))
        .collect();
    tools.sort_unstable();
    Some(Kit {
        made: Kit::made_at(&path),
        path: path.display().to_string(),
        tools,
        refused: None,
    })
}
