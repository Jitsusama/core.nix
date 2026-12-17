//! What a session says of the window it is drawn in: the window's
//! title, and the footer a viewer may draw for it.
//!
//! A footer is a session's own status line, said in its presence in
//! parts so that a viewer drawing the session lays them out in a line
//! of its own: `drawn`, whether the session still draws the line
//! itself, and the parts on its `left` and its `right`, each a `text`
//! and the `rank` it gives way by where the line is too narrow, and
//! its `tone` where it wants the person. A
//! presence is a stranger's words, so a footer is held to its shape
//! here, where every cell is made, and said whole or not at all: a
//! reader of a cell never meets one cut short, one wider than
//! [`PARTS_MOST`] parts a side of [`TEXT_MOST`] characters each, or
//! one whose text would steer the terminal it is drawn on.

use serde::Serialize;
use serde_json::Value;

/// The most parts a footer says on one side.
pub const PARTS_MOST: usize = 12;

/// The most characters a part's text reads.
pub const TEXT_MOST: usize = 80;

/// What a session's cell says of its window. The two are held as one
/// field in the room the title alone took, a boxed slice and a box,
/// since ten thousand cells are held at once and most say neither.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Window {
    /// Its window's title, where it is not the cell's `title`.
    #[serde(rename = "window", skip_serializing_if = "Option::is_none")]
    pub title: Option<Box<str>>,
    /// The footer its presence says, where that holds its shape.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub footer: Option<Box<Footer>>,
}

impl Window {
    /// What `session`'s record says of its window, for a cell titled
    /// `title`.
    pub(super) fn of(session: &Value, title: &str) -> Self {
        let window = session["title"].as_str();
        Self {
            title: window.filter(|window| *window != title).map(Box::from),
            footer: Footer::said(&session["presence"]["footer"]).map(Box::new),
        }
    }
}

/// A session's status line, in parts.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Footer {
    /// Whether the session draws the line itself, so a viewer leaves
    /// it alone.
    pub drawn: bool,
    /// The parts on its left, first to last.
    pub left: Box<[Part]>,
    /// The parts on its right, first to last.
    pub right: Box<[Part]>,
}

impl Footer {
    /// The footer `said` is, or none where it is anything but an
    /// object of `drawn`, a boolean, and `left` and `right`, each a
    /// list of at most [`PARTS_MOST`] parts, and no other key. Read
    /// field by field, so a list past its bound is never copied.
    fn said(said: &Value) -> Option<Self> {
        let fields = said.as_object().filter(|fields| fields.len() == 3)?;
        let side = |name: &str| -> Option<Box<[Part]>> {
            let parts = fields.get(name)?.as_array()?;
            (parts.len() <= PARTS_MOST)
                .then(|| parts.iter().map(Part::said).collect())
                .flatten()
        };
        Some(Self {
            drawn: fields.get("drawn")?.as_bool()?,
            left: side("left")?,
            right: side("right")?,
        })
    }
}

/// One part of a footer.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Part {
    /// What it reads.
    pub text: Box<str>,
    /// The order it gives way in where its line is too narrow, the
    /// greatest first.
    pub rank: u8,
    /// How much it wants the person, where it does. Written out only
    /// where said, so a part that says none reads as it always did.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tone: Option<Tone>,
}

/// How much a part wants the person. It names no ink: which a
/// viewer draws it in is the viewer's to choose.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Tone {
    /// A look when the person can.
    Warning,
    /// A look now.
    Alert,
}

impl Tone {
    /// The tone `said` names, or none where it is neither.
    fn said(said: &Value) -> Option<Self> {
        match said.as_str()? {
            "warning" => Some(Self::Warning),
            "alert" => Some(Self::Alert),
            _ => None,
        }
    }
}

impl Part {
    /// The part `said` is, or none where it is anything but an object
    /// of `text`, a string of at most [`TEXT_MOST`] characters a
    /// terminal draws as plain text, as a cell's subjects are,
    /// `rank`, a whole number from 0 to 255, and, where it says one,
    /// `tone`, `warning` or `alert`, and no other key. A tone that is
    /// neither is no part, as a key the shape doesn't name is none.
    fn said(said: &Value) -> Option<Self> {
        let fields = said.as_object()?;
        let tone = match fields.get("tone") {
            Some(tone) => Some(Tone::said(tone)?),
            None => None,
        };
        let keys = if tone.is_some() { 3 } else { 2 };
        if fields.len() != keys {
            return None;
        }
        let text = fields.get("text")?.as_str()?;
        let rank = u8::try_from(fields.get("rank")?.as_u64()?).ok()?;
        // Read no further than a character past the bound, so a long
        // text costs no more than a short one to pass over.
        let plain = |each: char| {
            !(each.is_control()
                || crate::forage::turns_direction(each)
                || crate::forage::unseen(each)
                || matches!(each, '\u{2028}' | '\u{2029}'))
        };
        let fits = text.chars().nth(TEXT_MOST).is_none() && text.chars().all(plain);
        fits.then(|| Self {
            text: text.into(),
            rank,
            tone,
        })
    }
}
