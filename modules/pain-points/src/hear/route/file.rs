//! The routes file beside the listener's state: what it says, what one
//! look at it found, and why routes that can't be used can't.

use crate::hear::heard::Heard;
use serde::Deserialize;
use std::fs;
use std::path::Path;

/// What one look at routes.json found, which a run judges by throughout:
/// a second look minutes on could find a file torn at the first gone, and
/// quote what the first kept apart (round 20261216T035852, F2).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub enum Found {
    /// No file of that name, nor a link by it.
    #[default]
    Gone,
    /// A file or link there that gave no routes, and why, in words that
    /// hold nothing the file said.
    Unread(String),
    /// Routes read whole.
    Read,
}

/// Why routes.json's text gave no routes, by the kind of fault and where
/// it stands, never in the parser's own words: those echo what they
/// refused, so `"apart":"sec001"`, a word where a list goes, put a cell
/// kept apart on the keeper's card (round 20261216T035852, F16).
fn torn(error: &serde_json::Error) -> String {
    use serde_json::error::Category;
    let what = match error.classify() {
        Category::Io => "it couldn't be read through",
        Category::Syntax => "it isn't JSON",
        Category::Data => "a key or a value isn't one it takes",
        Category::Eof => "it ends early",
    };
    format!("{what}, at line {} column {}", error.line(), error.column())
}

/// What the routes file, beside the listener's state, says: who findings
/// are from, where those no live cell takes go, and who keeps the misses
/// ledger.
///
/// A key it doesn't know is refused rather than skipped, so "nevr" can't
/// leave the void unguarded.
#[derive(Debug, Default, Clone, PartialEq, Eq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Routes {
    #[serde(default)]
    pub from: Option<String>,
    #[serde(default)]
    pub fallback: Option<String>,
    #[serde(default)]
    pub ledgers: Option<String>,
    /// Cells nothing is ever sent to, the void's among them, so a void
    /// begun somewhere its folder doesn't say is still never written to.
    #[serde(default)]
    pub never: Vec<String>,
    /// Read for nothing now. It named the cells the keeper was only told
    /// of a pain sent to; the keeper hears of no pain an owner was sent,
    /// so every cell is as one named here was. The key is still taken, as
    /// a routes.json naming it would else be refused whole and send
    /// nothing.
    #[serde(default, rename = "told")]
    pub(in crate::hear) _told: Vec<String>,
    /// Cells whose work lies outside the ledgers, as his own errands do:
    /// a pain said in one goes to that cell alone, never the fallback
    /// nor the keeper, and isn't written into the misses ledger, since
    /// its owner carries it and the misses ledger doesn't hold that
    /// work. A build from before this key refuses the file whole,
    /// so take `apart` out of routes.json before rolling back past it.
    #[serde(default)]
    pub apart: Vec<String>,
    /// What the look that read these found, which no file says.
    #[serde(skip)]
    pub found: Found,
}

impl Routes {
    /// Whether `address` is one nothing is ever sent to, in any case.
    pub fn refuses(&self, address: &str) -> bool {
        self.never.iter().any(|n| n.eq_ignore_ascii_case(address))
    }

    /// Whether the keeper hears nothing of a pain sent to `address`, in
    /// any case: never the fallback's, which went to no owner of its own,
    /// nor the ledgers' keeper's, which each late pain goes to for the
    /// misses ledger (#6842's round, F170).
    pub fn keeps_apart(&self, address: &str) -> bool {
        let named = |n: &Option<String>| {
            n.as_deref()
                .is_some_and(|n| n.eq_ignore_ascii_case(address))
        };
        !named(&self.fallback)
            && !named(&self.ledgers)
            && self.apart.iter().any(|n| n.eq_ignore_ascii_case(address))
    }

    /// Why these routes can't be used, as the look that read them found
    /// them. Only a routes file that isn't there, on a listener that
    /// never had one (`set_up` false), is a listener nobody set up; one
    /// there but unreadable, naming no one to send as, or gone from a
    /// listener that was set up, is a listener set up wrong, which must
    /// not read as a quiet hour.
    pub fn trouble(&self, set_up: bool) -> Option<String> {
        match &self.found {
            Found::Gone if set_up => Some(
                "routes.json is gone from a listener that was set up, so nothing was sent".into(),
            ),
            Found::Unread(why) => Some(format!(
                "routes.json can't be read ({why}), so nothing was sent"
            )),
            Found::Read if self.from.is_none() => {
                Some("routes.json names no one to send as, so nothing was sent".into())
            }
            Found::Gone | Found::Read => None,
        }
    }

    /// Whether anything may be sent: only with someone to send as, and
    /// cells named never to send to, as a routes file that names none
    /// most likely lost the void's line rather than meant it.
    pub fn sends(&self) -> bool {
        self.from.is_some() && !self.never.is_empty()
    }

    /// Whether nothing may be sent though the listener was set up:
    /// routes.json is there, or `set_up` says it once was. Such routes
    /// may have lost the cells they keep apart, so a run under them
    /// can't say which pains the keeper may hear.
    pub fn mute(&self, set_up: bool) -> bool {
        !self.sends() && (self.found != Found::Gone || set_up)
    }

    /// The routes file in the listener's state, or none named, with what
    /// the one look found. A link by that name to nothing is there and
    /// unread, never gone: following it alone said a listener whose
    /// routes dangled was one nobody set up.
    pub fn read(state: &Path) -> Self {
        let at = state.join("routes.json");
        let unread = |why: String| Self {
            found: Found::Unread(why),
            ..Self::default()
        };
        let text = match fs::read(&at) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return match fs::symlink_metadata(&at) {
                    Ok(_) => unread("it is a link to nothing".into()),
                    // No name there that can be told of: none named, as
                    // a listener nobody set up has it.
                    Err(_) => Self::default(),
                };
            }
            Err(e) => return unread(e.to_string()),
        };
        match serde_json::from_slice::<Self>(&text) {
            Ok(routes) => Self {
                found: Found::Read,
                ..routes
            },
            Err(e) => unread(torn(&e)),
        }
    }
}

/// Whether a pain shows its listener was once set up: sent to a cell,
/// or found said in one kept apart, which only a routes file that was
/// there does.
fn shows_set_up(pain: &Heard) -> bool {
    pain.apart_at.is_some() || pain.to.is_some() || pain.routed_at.is_some()
}

/// The file in the listener's state that says a routes file was once
/// there. It is kept for good, where the pains that show as much leave
/// with their age: routes gone after the last of them left read as a
/// listener nobody set up, whose hour quotes him (HBZALA 95beafe0).
const SET_UP: &str = "was-set-up";

/// Whether the listener in `state` was ever set up: its mark says so,
/// the look that read `routes` found a file there, or a pain of `kept`
/// shows one was. The first run to find it so lays the mark; a listener
/// nobody set up lays none, so it stays one.
pub fn set_up(state: &Path, routes: &Routes, kept: &[Heard]) -> bool {
    let mark = state.join(SET_UP);
    // A mark that can't be asked after is as one not there: what this
    // run finds decides, and lays it again.
    if fs::symlink_metadata(&mark).is_ok() {
        return true;
    }
    let shown = routes.found != Found::Gone || kept.iter().any(shows_set_up);
    if shown {
        // One that can't be laid is laid by the next run that finds the
        // listener set up; this run is judged by what it found.
        let _ = fs::write(
            &mark,
            "A routes.json was once beside this file, so the listener was set up.\n",
        );
    }
    shown
}
