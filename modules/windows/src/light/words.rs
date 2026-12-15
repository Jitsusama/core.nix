//! The words the light is said in, read once from the launcher's
//! vocabulary: Screens' own, Warmth's, the Room Light's and what sets
//! the Brightness. Apart from light.rs, which says the light in them,
//! since these change when a word does and that when the light does.

use std::collections::BTreeMap;

use serde_json::Value;

use super::brightness;

/// The words the light is said in, from the launcher's vocabulary.
#[derive(Clone, Debug, PartialEq)]
pub struct Words {
    /// Screens' own words (`displays`'s said), by key.
    said: BTreeMap<String, String>,
    /// Warmth's (`displays:warmth`'s said), by key.
    pub(super) warmth: BTreeMap<String, String>,
    /// The mark of each of Warmth's switches, by its id after `displays:`.
    pub(super) glyphs: BTreeMap<&'static str, String>,
    /// What the Room Light's bar runs between (`displays:room`'s said).
    pub(super) room: String,
    /// What sets the Brightness (`displays:brightness`'s said), by key.
    pub(super) brightness: BTreeMap<String, String>,
    /// A level's name, its share filled in for `{n}`.
    pub(super) level: String,
    /// What the level the screen is at says beside it.
    pub(super) chosen: String,
    /// How a switch stands, as Variable Refresh's says it.
    pub(super) on: String,
    pub(super) off: String,
}

/// The words of Screens' the light says, each said as its key where the
/// vocabulary lacks it.
const SAID: [&str; 7] = [
    "steps",
    "unread",
    "the-room",
    "on-its-way",
    "no-light",
    "at",
    "perCount",
];

/// The words of Warmth's the light says.
const WARMTH: [&str; 7] = [
    "until",
    "from",
    "waits",
    "following",
    "own",
    "via",
    "screen",
];

/// Warmth's switches, by their id after `displays:`.
const SWITCHES: [&str; 2] = ["night-light", "follow-room"];

/// The words of Brightness's that say what sets it.
const BRIGHTNESS: [&str; 3] = ["followsRoom", "followsRoomUnread", "everyFollows"];

impl Words {
    /// The light's words, `word` looking one up by its thing's id and
    /// path, as screens.rs's Words does, and `screens` Screens' own said,
    /// which also holds how each backlight is stepped and driven.
    #[must_use]
    pub fn read(word: &dyn Fn(&str, &[&str], &str) -> String, screens: &Value) -> Words {
        let mut said: BTreeMap<String, String> = screens
            .as_object()
            .into_iter()
            .flatten()
            .filter(|(key, _)| key.starts_with("stepping-") || key.starts_with("driven-"))
            .filter_map(|(key, value)| Some((key.clone(), value.as_str()?.to_owned())))
            .collect();
        for key in SAID {
            said.insert(key.to_owned(), word("displays", &["said", key], key));
        }
        let warmth = WARMTH
            .iter()
            .map(|key| {
                let said = word("displays:warmth", &["said", key], key);
                ((*key).to_owned(), said)
            })
            .collect();
        let glyphs = SWITCHES
            .iter()
            .map(|id| (*id, word(&format!("displays:{id}"), &["glyph"], "")))
            .collect();
        let brightness = BRIGHTNESS
            .iter()
            .map(|key| {
                let said = word("displays:brightness", &["said", key], key);
                ((*key).to_owned(), said)
            })
            .collect();
        Words {
            said,
            warmth,
            glyphs,
            room: word("displays:room", &["said", "hears"], "hears"),
            brightness,
            level: word(brightness::LEVEL, &["name"], "{n}%"),
            chosen: word("displays", &["said", "chosen"], "chosen"),
            on: word("displays:variable", &["said", "on"], "on"),
            off: word("displays:variable", &["said", "off"], "off"),
        }
    }

    pub(super) fn said(&self, key: &str) -> &str {
        self.said.get(key).map_or("", String::as_str)
    }
}
