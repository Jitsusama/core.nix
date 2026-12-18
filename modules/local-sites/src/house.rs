//! An act on the house: a change a page asks of a device net's Home
//! keeps (modules/net's src/home/act.rs), as the launcher's rows ask it.
//! A page names it as the act `home`, with what it does and to which
//! device: `set` a control `to` a value, `press` a key, or `open` or
//! `close` an app. The gate holds each word to a plain one of a few
//! letters (gate.rs) and the server writes net's own ask whole from them,
//! `{"ask": "home", "do", "device", ...}`, so nothing else a page says
//! reaches net. net decides what each word may be and refuses the rest,
//! and the server passes its answer on in net's own code and words.
//!
//! Drawing a lock's bolt opens the door, so an unlock is passed only
//! marked `sure`, which a page says only once the person pressed a second
//! time: the page's sure step, as the launcher's Unlock Now row is its
//! own. net then opens it only for a program of the person's own, which
//! the server is (who-asked), so net's refusal of a session's command
//! stops nothing asked through here: the server asks an unlock only of a
//! browser proven within the last minute, once (proof.rs, page.rs).

use std::time::Duration;

use serde_json::{Value, json};

use crate::act::{Asking, Missed, Road};

/// The act a page names to change the house.
pub const ACT: &str = "home";

/// The most characters of net's own words a page is told, as of the
/// node's (act.rs).
const WORDS: usize = 200;

/// The most characters of a device's id, a control's, a key's or a
/// value's word, and an app's id. net's ids are a hardware address or an
/// eero's number behind a word, and a TV's app ids a dozen digits or a
/// dotted name.
const DEVICE_MOST: usize = 64;
const WORD_MOST: usize = 32;
const APP_MOST: usize = 64;

/// The control and the value that unlock a door, which pass only `sure`.
const UNLOCK: (&str, &str) = ("bolt", "unlocked");

/// Why an unlock unmarked is refused.
const UNSURE: &str = "unlocking opens the door, so a page asks it only marked sure, once \
                      the person has pressed it a second time";

/// net, asked an act on the house. A thermostat's write waits on its
/// pairing's three answers of up to 20 seconds each, and a TV's standby
/// on its turn of up to 55, so net has longer than the node; still less
/// than a page waits (kit/act.ts's `HOUSE_WAIT`).
pub const NET: Road = Road {
    patience: Duration::from_secs(75),
    untaken: "net's socket didn't take the connection in seventy-five seconds",
    silent: "net gave no answer in seventy-five seconds, so it may have done it",
};

/// What an act on the house does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Does {
    /// A control set to a value, as a thermostat's heat to 21.5.
    Set { control: String, to: String },
    /// A key pressed, as a TV's volume up.
    Press { key: String },
    /// An app opened, or closed where `open` is false, by its id.
    App { app: String, open: bool },
}

/// An act on the house the gate passed: what it does, and to which
/// device, by net's id for it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct House {
    pub does: Does,
    pub device: String,
}

impl House {
    /// The act on the house a page's `said` asks, or why it is none: a
    /// device and what is done to it, each a plain word, and an unlock
    /// marked sure.
    pub fn from(said: &Value) -> Result<Self, String> {
        let device = plain(said, "device", DEVICE_MOST, ":._-")?;
        let does = match said.get("do").and_then(Value::as_str) {
            Some("set") => {
                let control = plain(said, "control", WORD_MOST, "-")?;
                let to = plain(said, "to", WORD_MOST, ".-")?;
                let sure = said.get("sure") == Some(&Value::Bool(true));
                if (control.as_str(), to.as_str()) == UNLOCK && !sure {
                    return Err(UNSURE.to_owned());
                }
                Does::Set { control, to }
            }
            Some("press") => Does::Press {
                key: plain(said, "key", WORD_MOST, "-")?,
            },
            Some(verb @ ("open" | "close")) => Does::App {
                app: plain(said, "app", APP_MOST, "._")?,
                open: verb == "open",
            },
            _ => {
                return Err(
                    "an act on the house does one of set, press, open and close, \
                            named as `do`"
                        .to_owned(),
                );
            }
        };
        Ok(Self { does, device })
    }

    /// Whether the act draws a lock's bolt, which opens the door.
    pub fn unlocks(&self) -> bool {
        let unlock = |control: &str, to: &str| (control, to) == UNLOCK;
        matches!(&self.does, Does::Set { control, to } if unlock(control, to))
    }

    /// What a kept line names the act by: what it does, in a few words.
    fn kept_as(&self) -> String {
        match &self.does {
            Does::Set { control, to } => format!("{ACT} set {control} to {to}"),
            Does::Press { key } => format!("{ACT} press {key}"),
            Does::App { app, open: true } => format!("{ACT} open {app}"),
            Does::App { app, open: false } => format!("{ACT} close {app}"),
        }
    }

    /// net's own ask for the act, as the launcher's rows ask it. An
    /// unlock goes as net takes one from them, unmarked: net reads who
    /// asks, not what a page said.
    pub fn asked(&self) -> Value {
        let device = &self.device;
        match &self.does {
            Does::Set { control, to } => {
                json!({"ask": ACT, "do": "set", "device": device, "control": control, "to": to})
            }
            Does::Press { key } => json!({"ask": ACT, "do": "press", "device": device, "key": key}),
            Does::App { app, open } => {
                let verb = if *open { "open" } else { "close" };
                json!({"ask": ACT, "do": verb, "device": device, "app": app})
            }
        }
    }

    /// What the page is answered under its `id` from what net `said`:
    /// `acted` with the device, or an error in net's own code and words,
    /// told apart where nothing reached net.
    fn answered(&self, id: &Value, said: Result<Value, Missed>) -> Value {
        let error = |code: &str, why: &str| daemon_serve::asks::error(id, code, why);
        let said = match said {
            Ok(said) => said,
            Err(missed) => return error(missed.code(), &missed.to_string()),
        };
        if let Some(refused) = said.get("error") {
            let named = |part| refused.get(part).and_then(Value::as_str);
            // net's codes are a word each; anything else it says is told as
            // a refusal, so no answer writes a code of its own making.
            let code = named("code").filter(|code| plain_word(code, WORD_MOST, "-"));
            let why = named("said").or_else(|| named("message")).or(code);
            let why: String = why
                .unwrap_or("it gave no reason")
                .chars()
                .take(WORDS)
                .collect();
            return error(code.unwrap_or("refused"), &why);
        }
        if said.get("done") != Some(&Value::Bool(true)) {
            return error(
                "unanswered",
                &Missed::sent("net's answer said neither that it was done nor why not").to_string(),
            );
        }
        json!({"id": id, "acted": {"act": ACT, "device": self.device}})
    }
}

impl Asking for House {
    fn road(&self) -> &'static Road {
        &NET
    }

    fn named(&self) -> String {
        self.kept_as()
    }

    fn whom(&self) -> &str {
        &self.device
    }

    fn ask(&self, _now: u128) -> Value {
        self.asked()
    }

    fn answer(&self, id: &Value, said: Result<Value, Missed>) -> Value {
        self.answered(id, said)
    }
}

/// The word `said` gives as `field`, where it is one of ASCII letters,
/// digits and the marks `marks`, opening with a letter or a digit, `most`
/// at most; or why not.
fn plain(said: &Value, field: &str, most: usize, marks: &str) -> Result<String, String> {
    match said.get(field).and_then(Value::as_str) {
        Some(word) if plain_word(word, most, marks) => Ok(word.to_owned()),
        Some(_) => Err(format!(
            "an act on the house names its {field} as a plain word: ASCII letters, digits \
             and {}, {most} at most",
            marks
                .chars()
                .map(String::from)
                .collect::<Vec<_>>()
                .join(" ")
        )),
        None => Err(format!(
            "this act on the house names its {field}, as `{field}`"
        )),
    }
}

/// Whether `word` is ASCII letters, digits and `marks`, opening with a
/// letter or a digit, `most` at most.
fn plain_word(word: &str, most: usize, marks: &str) -> bool {
    let opens = word
        .bytes()
        .next()
        .is_some_and(|first| first.is_ascii_alphanumeric());
    opens
        && word.len() <= most
        && word
            .chars()
            .all(|each| each.is_ascii_alphanumeric() || marks.contains(each))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn passed(said: &Value) -> House {
        House::from(said).unwrap_or_else(|why| panic!("{said} was refused: {why}"))
    }

    #[test]
    fn each_act_on_the_house_is_nets_own_ask_and_nothing_more() {
        let cases = [
            (
                json!({"act": "home", "do": "set", "device": "mac:02:00:00:00:00:0d",
                    "control": "heat", "to": "21.5", "from": "someone", "ask": "steer"}),
                json!({"ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0d",
                    "control": "heat", "to": "21.5"}),
                "home set heat to 21.5",
            ),
            (
                json!({"do": "press", "device": "mac:02:00:00:00:00:90", "key": "volume-up"}),
                json!({"ask": "home", "do": "press", "device": "mac:02:00:00:00:00:90",
                    "key": "volume-up"}),
                "home press volume-up",
            ),
            (
                json!({"do": "open", "device": "mac:02:00:00:00:00:90", "app": "111299001912"}),
                json!({"ask": "home", "do": "open", "device": "mac:02:00:00:00:00:90",
                    "app": "111299001912"}),
                "home open 111299001912",
            ),
            (
                json!({"do": "close", "device": "mac:02:00:00:00:00:90",
                    "app": "org.tizen.browser"}),
                json!({"ask": "home", "do": "close", "device": "mac:02:00:00:00:00:90",
                    "app": "org.tizen.browser"}),
                "home close org.tizen.browser",
            ),
            (
                json!({"do": "set", "device": "mac:02:00:00:00:00:0a", "control": "bolt",
                    "to": "unlocked", "sure": true}),
                json!({"ask": "home", "do": "set", "device": "mac:02:00:00:00:00:0a",
                    "control": "bolt", "to": "unlocked"}),
                "home set bolt to unlocked",
            ),
        ];
        for (said, asked, named) in cases {
            let house = passed(&said);
            assert_eq!(
                house.ask(0),
                asked,
                "{said} is asked otherwise than net takes it"
            );
            assert_eq!(house.named(), named, "{said} is kept by other words");
        }
    }

    #[test]
    fn an_unlock_passes_only_marked_sure_and_a_lock_needs_no_mark() {
        let unlock = |sure: Value| {
            json!({"do": "set", "device": "mac:02:00:00:00:00:0a", "control": "bolt",
                "to": "unlocked", "sure": sure})
        };
        for unsure in [json!(false), json!("true"), json!(1), Value::Null] {
            assert_eq!(
                House::from(&unlock(unsure.clone())),
                Err(UNSURE.to_owned()),
                "an unlock marked {unsure} passed"
            );
        }
        let lock = json!({"do": "set", "device": "mac:02:00:00:00:00:0a", "control": "bolt",
            "to": "locked"});
        assert!(
            House::from(&lock).is_ok(),
            "a lock was held to the sure step"
        );
    }

    #[test]
    fn a_word_out_of_shape_is_refused_by_its_field() {
        let set = |device: &str, control: &str, to: &str| json!({"do": "set", "device": device, "control": control, "to": to});
        let cases = [
            (set("mac:02 00", "heat", "21"), "device"),
            (set("-mac", "heat", "21"), "device"),
            (set(&"a".repeat(65), "heat", "21"), "device"),
            (set("modem", "heat\n", "21"), "control"),
            (set("modem", "heat", "21; rm"), "to"),
            (set("modem", "heat", "-1"), "to"),
            (set("modem", "heat", &"2".repeat(33)), "to"),
            (
                json!({"do": "press", "device": "modem", "key": "volume up"}),
                "key",
            ),
            (
                json!({"do": "open", "device": "modem", "app": "../app"}),
                "app",
            ),
            (json!({"do": "open", "device": "modem"}), "app"),
            (
                json!({"do": "set", "control": "heat", "to": "21"}),
                "device",
            ),
        ];
        for (said, field) in cases {
            let why = House::from(&said).expect_err(&format!("{said} passed"));
            assert!(
                why.contains(&format!("its {field}")),
                "{said} refused for {why}"
            );
        }
        let unknown = json!({"do": "forget", "device": "modem"});
        let why = House::from(&unknown).expect_err("a forget passed");
        assert!(why.contains("set, press, open and close"), "{why}");
    }

    fn heat() -> House {
        passed(
            &json!({"do": "set", "device": "mac:02:00:00:00:00:0d", "control": "heat",
            "to": "21.5"}),
        )
    }

    #[test]
    fn what_net_did_is_told_as_acted_on_its_device() {
        let told = heat().answer(&json!(3), Ok(json!({"id": 2, "done": true})));
        assert_eq!(
            told,
            json!({"id": 3, "acted": {"act": "home", "device": "mac:02:00:00:00:00:0d"}})
        );
    }

    #[test]
    fn what_net_refused_is_told_in_its_own_code_and_words() {
        let refused = json!({"id": 2, "error": {"code": "not-the-persons",
            "message": "unlocking opens the door", "said": "unlocking opens the door"}});
        assert_eq!(
            heat().answer(&json!(4), Ok(refused)),
            json!({"id": 4, "error": {"code": "not-the-persons",
                "message": "unlocking opens the door"}})
        );
        let odd = json!({"id": 2, "error": {"code": "two words", "message": "x".repeat(900)}});
        let told = heat().answer(&json!(4), Ok(odd));
        assert_eq!(
            told["error"]["code"], "refused",
            "a code out of shape was passed on"
        );
        assert_eq!(
            told["error"]["message"].as_str().map(str::len),
            Some(WORDS),
            "net's words are told to a most"
        );
    }

    #[test]
    fn an_act_never_sent_is_told_apart_from_one_sent_and_unanswered() {
        let told = |said| heat().answer(&json!(5), said);
        assert_eq!(
            told(Err(Missed::unsent("No such file or directory")))["error"]["code"],
            "unsteered"
        );
        assert_eq!(
            told(Err(Missed::sent(NET.silent)))["error"]["code"],
            "unanswered"
        );
        assert_eq!(
            told(Ok(json!({"id": 2, "ok": true})))["error"]["code"],
            "unanswered",
            "an answer out of shape is one sent that may have gone"
        );
    }
}
