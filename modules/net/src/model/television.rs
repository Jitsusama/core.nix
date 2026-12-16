//! What a television says, as the record keeps it on its device: its
//! power, the app on its screen and the apps it has, read from the set
//! itself (src/sources/samsung.rs, src/television/apps.rs).

use serde::{Deserialize, Serialize};

/// What a television says of itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Television {
    /// Whether it's on or in standby, in its own word; none in a minute
    /// it didn't answer, or, while it's answering, when it didn't say.
    pub power: Option<String>,
    /// Whether it answered as a TV this minute; a TV heard before keeps
    /// its name and role while it's silent or answers as something else.
    pub answering: bool,
    /// The app on its screen, asked while it's on; none while it shows
    /// none net knows, such as an input or its own home screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app: Option<ScreenApp>,
    /// The apps it says it has, in its own order, by the names `apps.txt`
    /// gives them: those it answered as an app at its screen's last look
    /// or one before and hasn't said it hasn't since. None until one
    /// answers, so none while its asks are only held to make again, and
    /// none again past a few failed looks in a row until one answers;
    /// ids `apps.txt` doesn't name left out.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub apps: Vec<ScreenApp>,
}

/// An app on a TV's screen: Samsung's id for it, and its name.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScreenApp {
    pub id: String,
    pub name: String,
}
