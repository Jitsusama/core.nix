//! What a quest leaves open and how cells stand, as a node answers
//! them, and the words of the wire's own an ask names such a view by.

use serde::{Deserialize, Serialize};

use super::{Document, Hypha, Kept};

/// The word that asks for a quest's open view ([`Open`]), standing
/// where a document's name would.
pub const OPEN: &str = "open";

/// The word that asks for the open view of one cell ([`Cells`]),
/// standing where a document's name would, with the cell's id or an
/// address of its where a quest's id would.
pub const CELL: &str = "cell";

/// The word that asks for the open view of each cell of one machine
/// ([`Cells`]), standing where a document's name would, with the
/// machine's name where a quest's id would.
pub const CELLS: &str = "cells";

/// What an ask names with a word of the wire's own where a document's
/// name would stand: something the answering node says of the subject
/// in its own bounded words, which is no document of it. Each word is
/// one no document is ever named, having no `.md` and no folder, and
/// every view's word stands here, so none is taken twice.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum View {
    /// What a quest leaves open ([`Open`]), asked by [`OPEN`].
    Open,
    /// How one cell stands ([`Cells`]), asked by [`CELL`].
    Cell,
    /// How each cell of one machine stands ([`Cells`]), asked by
    /// [`CELLS`].
    Cells,
}

impl View {
    /// The view `name` asks for, where it is a view's word whole and
    /// as written: any other name, one that differs by a letter's case
    /// or holds the word in a path among them, names a document and is
    /// held to every rule a document is.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        match name {
            OPEN => Some(Self::Open),
            CELL => Some(Self::Cell),
            CELLS => Some(Self::Cells),
            _ => None,
        }
    }

    /// The word that asks for this view.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Open => OPEN,
            Self::Cell => CELL,
            Self::Cells => CELLS,
        }
    }

    /// Whether `answer` is this view's own and nothing else: a quest's
    /// open view beside its record, or a cell's view beside no record
    /// at all, since it is of no quest. Nothing else crosses a link
    /// for a view's word, nor is taken for one.
    #[must_use]
    pub fn answers(self, answer: &Hypha) -> bool {
        match (self, &answer.document) {
            (Self::Open, Some(Document::Open(_))) => true,
            (Self::Cell | Self::Cells, Some(Document::Cells(_))) => answer.record.is_null(),
            _ => false,
        }
    }
}

/// What a quest leaves open, as the node whose store holds it says to
/// a cell that has none of its files: of each document its record
/// names but its journey, the stage and the first line of each item
/// left unticked; its README's Summary; and the sessions working on
/// it. Each is cut short and none shaped like a token is said, and a
/// quest that keeps its documents home says only that it does.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Open {
    /// The first paragraph of its README's Summary, cut; none where it
    /// has none, or it holds something shaped like a token.
    #[serde(default)]
    pub summary: Option<String>,
    /// Each document its record names, but its journey.
    #[serde(default)]
    pub documents: Vec<Opened>,
    /// The sessions the answering node knows work on it.
    #[serde(default)]
    pub holders: Vec<Holder>,
    /// Whether it keeps its documents home, so that none is said.
    #[serde(default)]
    pub home: bool,
    /// Whether more stood open than one answer says.
    #[serde(default)]
    pub more: bool,
}

impl Open {
    /// Cuts this view, where it says its quest keeps its documents
    /// home, and `record`, the record beside it, to what is said of
    /// such a quest to an end it wasn't given: that it is kept home,
    /// and which quest it is, by its id and the key and kind that
    /// say no more than the id does. No title, status, priority or
    /// parent, each a word its README says and the title maybe the
    /// matter itself; no document's name; and nobody who works on
    /// it, since a session's own row says its quest's title. The
    /// node that answers cuts it so, and so does each link's end it
    /// crosses, whatever its node said.
    pub fn keeps_home(&mut self, record: &mut serde_json::Value) {
        if !self.home {
            return;
        }
        *self = Self {
            home: true,
            ..Self::default()
        };
        let mut alone = serde_json::Map::new();
        for field in ["id", "key", "kind"] {
            if let Some(said) = record.get_mut(field) {
                alone.insert(field.to_owned(), said.take());
            }
        }
        alone.insert("documents".to_owned(), serde_json::Value::Array(Vec::new()));
        *record = serde_json::Value::Object(alone);
    }
}

/// What one document of a quest leaves open.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Opened {
    /// The name its quest's record lists it under.
    pub name: String,
    /// The stage its front matter says, where that is one plain word.
    #[serde(default)]
    pub stage: Option<String>,
    /// Each item it leaves unticked, in the order it holds them.
    #[serde(default)]
    pub items: Vec<OpenItem>,
    /// Why nothing of it is said, where nothing is.
    #[serde(default)]
    pub kept: Option<Kept>,
    /// How many unticked items it holds that aren't said: each shaped
    /// like a token, and each past what one answer says.
    #[serde(default)]
    pub dropped: u64,
}

/// One item a document leaves unticked.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct OpenItem {
    /// The line of the document it stands on, counted from one.
    pub line: u64,
    /// The heading it stands under, cut; none where it stands under
    /// none that is said.
    #[serde(default)]
    pub heading: Option<String>,
    /// Its first line, cut.
    pub text: String,
    /// Whether its first line was longer than is said.
    #[serde(default)]
    pub cut: bool,
}

/// A session that works on a quest, as the answering node knows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Holder {
    /// Its address.
    pub address: String,
    /// The machine it runs on.
    pub machine: String,
    /// How it stands: busy, idle, ended or unreachable.
    pub state: String,
    /// Since when it has stood so, where it says a time.
    #[serde(default)]
    pub since: Option<String>,
    /// When its last turn ended, where the answering node holds that;
    /// never when it was last heard.
    #[serde(default)]
    pub last_turn: Option<String>,
}

/// How cells stand, as the node that holds a whole presence of each
/// says to a cell that can't read them: the open view of one cell or
/// of each of one machine's. It names no quest and says nothing a
/// cell's own files hold.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cells {
    /// The machine whose node answered.
    pub machine: String,
    /// Each cell asked for that the answering node holds.
    #[serde(default)]
    pub cells: Vec<Cell>,
    /// Whether it holds more of them than one answer says.
    #[serde(default)]
    pub more: bool,
}

/// One cell, as the answering node knows it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Cell {
    /// Its session's id.
    pub id: String,
    /// The addresses it goes by.
    #[serde(default)]
    pub addresses: Vec<String>,
    /// The machine it runs on.
    pub machine: String,
    /// How it stands: busy, idle, ended or unreachable.
    pub state: String,
    /// Since when it has stood so, where it says a time.
    #[serde(default)]
    pub since: Option<String>,
    /// When its last turn ended, where the answering node holds that;
    /// never when it was last heard.
    #[serde(default)]
    pub last_turn: Option<String>,
    /// Its title on one line, cut as a stub's is; none where it has
    /// none, or it holds something shaped like a token.
    #[serde(default)]
    pub title: Option<String>,
    /// Whether its hold still runs a program, said only by the node of
    /// the machine it runs on, of a hold that node keeps.
    #[serde(default)]
    pub process: Option<bool>,
    /// The memory that program and all below it hold resident, in
    /// bytes, where that node could add it up.
    #[serde(default)]
    pub memory: Option<u64>,
}
