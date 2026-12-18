//! What a client asks on the interface, read from its line, and how a
//! refusal is answered.

use serde_json::{Value, json};

use crate::carry::Standing;

/// A steer as a client asks it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SteerAsk {
    /// The session's address.
    pub address: String,
    /// What is said, in the harness's own shape.
    pub said: Value,
    /// Which of the person's surfaces asks it, as its asker says
    /// it under `surface`, whole and unjudged: what a surface is
    /// named by is the daemon's to say ([`super::Steers::steer`]).
    /// None where it is left out.
    pub surface: Option<Value>,
}

/// A carry as a client asks it, or the taking back of one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CarryAsk {
    /// The quest, by its id.
    pub quest: String,
    /// The machine it goes to.
    pub to: String,
    /// Why, where a program asks it: the person's own carry says
    /// none. A `why` that is no string is passed over.
    pub why: Option<String>,
    /// How long the order a program asks stands, as `stands`, or
    /// that it is taken back ([`Standing`]).
    pub standing: Standing,
}

/// What a client asks, by the `id` it is answered with.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ask {
    /// The client's own id for it, echoed in every answer to it.
    pub id: Value,
    /// What it asks.
    pub what: What,
}

/// The asks the interface knows.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum What {
    /// Which version and kinds this daemon speaks.
    Hello,
    /// The records of these keys, of those held.
    Get(Vec<String>),
    /// Every record of a kind, at most `limit` of them.
    List {
        /// The kind.
        kind: String,
        /// At most how many, or all.
        limit: Option<usize>,
        /// Only these fields of each, as `fields` reads them, or all.
        fields: Option<Vec<String>>,
    },
    /// The records of a kind, or of these keys of it, then each change.
    Watch {
        /// The kind.
        kind: String,
        /// Only these keys, or all of the kind.
        keys: Option<Vec<String>>,
        /// Only a change moving one of these fields, or bringing or taking
        /// a record, is sent, with all that moved since the last send; or
        /// every change.
        when: Option<Vec<String>>,
        /// Fields whose changes say only what moved inside them, of those
        /// the kind's `hello` names `deep`; others come whole.
        deep: Vec<String>,
        /// At most how many, and only which of their fields, as a list
        /// of the same reads them.
        cut: super::cut::Cut,
    },
    /// The end of the watch asked with this id.
    Unwatch,
    /// What the person says, put to the session going by its
    /// `address` ([`SteerAsk`]).
    Steer(SteerAsk),
    /// How the daemon and each of its sources stand.
    Health,
    /// An update of `machine` to its configuration's main.
    Update {
        /// The machine's name.
        machine: String,
    },
    /// The person's own carry of `quest`'s sessions to the machine `to`,
    /// from whichever machine runs them; or, said with `why`, a
    /// program's ask that the machine the quest's session runs on carry it
    /// to the machine `to`; or, asked as `carry-withdrawn`, a program's
    /// taking back of the order such an ask left standing.
    Carry(CarryAsk),
    /// A search of what sessions wrote, as the ask's line says it: the
    /// sessions it names with the words each is searched for, how many
    /// lines it asks of each and how long it waits. The daemon that
    /// answers it reads and bounds it; this interface only hands it on.
    Recall(Value),
    /// The sessions the viewers this client draws for show now, in
    /// place of all its connection said before.
    Shows(super::shows::Shown),
}

/// Why an ask can't be answered, by the interface's codes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Refusal {
    /// An ask this daemon doesn't know.
    UnknownAsk(String),
    /// A kind this daemon doesn't hold.
    UnknownKind(String),
    /// A line that isn't an ask at all.
    NotAnAsk(String),
    /// A steer that is none by what it says, and why: nobody takes
    /// it however often it is asked, where one that is
    /// [`Self::Refused`] may be told once it is asked again.
    NotASteer(String),
    /// A steer handed nowhere because the machine its session runs
    /// on is out of reach, and why: nothing of it was written, so
    /// it may be kept and asked again as it stands.
    Unreached(String),
    /// An ask understood, which the daemon couldn't do, and why.
    Refused(String),
}

impl Refusal {
    /// The interface's code for it.
    #[must_use]
    pub fn code(&self) -> &'static str {
        match self {
            Self::UnknownAsk(_) => "unknown-ask",
            Self::UnknownKind(_) => "unknown-kind",
            Self::NotAnAsk(_) => "not-an-ask",
            Self::NotASteer(_) => "not-a-steer",
            Self::Unreached(_) => "unreached",
            Self::Refused(_) => "refused",
        }
    }

    /// What it says, for a person.
    #[must_use]
    pub fn message(&self) -> String {
        match self {
            Self::UnknownAsk(ask) => format!("this node doesn't answer {ask:?}"),
            Self::UnknownKind(kind) => format!("this node holds no {kind:?}"),
            Self::NotAnAsk(why) => format!("not an ask: {why}"),
            Self::NotASteer(why) | Self::Unreached(why) | Self::Refused(why) => why.clone(),
        }
    }
}

/// The ask a line holds, or why it isn't one, with the `id` it gave if
/// it gave one, so even a refusal is answered to it.
///
/// # Errors
///
/// A line that isn't a JSON object with an `ask`, or asks what this
/// node doesn't know.
pub fn read(line: &str) -> Result<Ask, (Value, Refusal)> {
    let value: Value = serde_json::from_str(line)
        .map_err(|error| (Value::Null, Refusal::NotAnAsk(error.to_string())))?;
    let id = value.get("id").cloned().unwrap_or(Value::Null);
    let refused = |refusal| (id.clone(), refusal);
    let Some(ask) = value.get("ask").and_then(Value::as_str) else {
        return Err(refused(Refusal::NotAnAsk("it names no `ask`".to_owned())));
    };
    let kind = || {
        value
            .get("kind")
            .and_then(Value::as_str)
            .map(str::to_owned)
            .ok_or_else(|| refused(Refusal::NotAnAsk(format!("{ask:?} names no `kind`"))))
    };
    let named = |field: &str, missing: &str| {
        value
            .get(field)
            .and_then(Value::as_str)
            .filter(|named| !named.is_empty())
            .map(str::to_owned)
            .ok_or_else(|| refused(Refusal::NotAnAsk(missing.to_owned())))
    };
    let keys = |name| {
        value.get(name).and_then(Value::as_array).map(|keys| {
            keys.iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
    };
    let limit = || {
        value
            .get("limit")
            .and_then(Value::as_u64)
            .and_then(|limit| usize::try_from(limit).ok())
    };
    let fields = || {
        value
            .get("fields")
            .map(super::fields::read)
            .transpose()
            .map_err(|why| refused(Refusal::NotAnAsk(why)))
    };
    let what = match ask {
        "hello" => What::Hello,
        "get" => What::Get(keys("keys").unwrap_or_default()),
        "list" => What::List {
            kind: kind()?,
            limit: limit(),
            fields: fields()?,
        },
        "watch" => What::Watch {
            kind: kind()?,
            keys: keys("keys"),
            when: keys("when"),
            deep: keys("deep").unwrap_or_default(),
            cut: super::cut::Cut {
                limit: limit(),
                fields: fields()?,
            },
        },
        "unwatch" => What::Unwatch,
        "health" => What::Health,
        "steer" => What::Steer(SteerAsk {
            address: named("address", "a steer names no `address`")?,
            said: value
                .get("steer")
                .filter(|said| said.is_object())
                .cloned()
                .ok_or_else(|| refused(Refusal::NotAnAsk("a steer says nothing".to_owned())))?,
            surface: value.get("surface").cloned(),
        }),
        "update" => What::Update {
            machine: named("machine", "an update names no `machine`")?,
        },
        "carry" => What::Carry(CarryAsk {
            quest: named("quest", "a carry names no `quest`")?,
            to: named("to", "a carry names no machine it goes `to`")?,
            why: value.get("why").and_then(Value::as_str).map(str::to_owned),
            standing: Standing::said(&value),
        }),
        "carry-withdrawn" => What::Carry(CarryAsk {
            quest: named("quest", "a taking back names no `quest`")?,
            to: named("to", "a taking back names no machine its carry went `to`")?,
            why: None,
            standing: Standing::WITHDRAWN,
        }),
        "recall" => What::Recall(value.clone()),
        "shows" => {
            let keys = value.get("keys").and_then(Value::as_array);
            let unnamed = || refused(Refusal::NotAnAsk("a shows names no `keys`".to_owned()));
            What::Shows(super::shows::Shown::read(keys.ok_or_else(unnamed)?))
        }
        other => return Err(refused(Refusal::UnknownAsk(other.to_owned()))),
    };
    Ok(Ask { id, what })
}

/// The answer to `id` that it was refused, and why.
#[must_use]
pub fn refused(id: &Value, refusal: &Refusal) -> Value {
    json!({"id": id, "error": {"code": refusal.code(), "message": refusal.message()}})
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_ask_is_read_with_its_id_and_a_refusal_is_answered_to_it() {
        assert_eq!(
            read(r#"{"id":4,"ask":"watch","kind":"session","keys":["session:a"]}"#),
            Ok(Ask {
                id: json!(4),
                what: What::Watch {
                    kind: "session".to_owned(),
                    keys: Some(vec!["session:a".to_owned()]),
                    when: None,
                    deep: Vec::new(),
                    cut: crate::daemon::cut::Cut::default(),
                },
            }),
            "a watch names its kind and keys"
        );
        let Err((id, refusal)) = read(r#"{"id":"x","ask":"juggle"}"#) else {
            panic!("an unknown ask is refused");
        };
        assert_eq!(
            refused(&id, &refusal),
            json!({"id": "x", "error": {
                "code": "unknown-ask",
                "message": "this node doesn't answer \"juggle\""
            }}),
            "with the interface's code, to the id it gave"
        );
        assert_eq!(
            read(r#"{"id":5,"ask":"list"}"#).map_err(|(_, refusal)| refusal.code()),
            Err("not-an-ask"),
            "a list names its kind"
        );
        assert_eq!(
            read(r#"{"id":6,"ask":"list","kind":"session","fields":["presence.repo"]}"#),
            Ok(Ask {
                id: json!(6),
                what: What::List {
                    kind: "session".to_owned(),
                    limit: None,
                    fields: Some(vec!["presence.repo".to_owned()]),
                },
            }),
            "a list may name the fields it reads"
        );
        assert_eq!(
            read(r#"{"id":7,"ask":"list","kind":"session","fields":"presence"}"#)
                .map_err(|(id, refusal)| (id, refusal.code())),
            Err((json!(7), "not-an-ask")),
            "its fields are a list of paths"
        );
    }

    #[test]
    fn a_steer_is_read_with_whom_it_is_for_and_what_it_says() {
        assert_eq!(
            read(r#"{"id":6,"ask":"steer","address":"AB12CD","steer":{"act":"pause"}}"#),
            Ok(Ask {
                id: json!(6),
                what: What::Steer(SteerAsk {
                    address: "AB12CD".to_owned(),
                    said: json!({"act": "pause"}),
                    surface: None,
                }),
            }),
            "a steer names its session's address and what is said"
        );
        for nothing in [
            r#"{"id":7,"ask":"steer","steer":{"act":"pause"}}"#,
            r#"{"id":7,"ask":"steer","address":"","steer":{"act":"pause"}}"#,
            r#"{"id":7,"ask":"steer","address":"AB12CD"}"#,
            r#"{"id":7,"ask":"steer","address":"AB12CD","steer":"pause"}"#,
        ] {
            assert_eq!(
                read(nothing).map_err(|(id, refusal)| (id, refusal.code())),
                Err((json!(7), "not-an-ask")),
                "a steer for nobody, or saying nothing, isn't one: {nothing}"
            );
        }
    }

    #[test]
    fn a_carry_is_read_with_its_quest_and_where_it_goes() {
        assert_eq!(
            read(r#"{"id":8,"ask":"carry","quest":"QEST-1","to":"tern"}"#),
            Ok(Ask {
                id: json!(8),
                what: What::Carry(CarryAsk {
                    quest: "QEST-1".to_owned(),
                    to: "tern".to_owned(),
                    why: None,
                    standing: Standing::default(),
                }),
            }),
            "a carry names its quest and the machine it goes to"
        );
        let reasoned =
            read(r#"{"id":8,"ask":"carry","quest":"QEST-1","to":"tern","why":"more room"}"#);
        assert!(
            format!("{reasoned:?}").contains("more room"),
            "a carry a program asks says why: {reasoned:?}"
        );
        for nothing in [
            r#"{"id":9,"ask":"carry","to":"tern"}"#,
            r#"{"id":9,"ask":"carry","quest":"","to":"tern"}"#,
            r#"{"id":9,"ask":"carry","quest":"QEST-1"}"#,
            r#"{"id":9,"ask":"carry","quest":"QEST-1","to":7}"#,
        ] {
            assert_eq!(
                read(nothing).map_err(|(id, refusal)| (id, refusal.code())),
                Err((json!(9), "not-an-ask")),
                "a carry of no quest, or to nowhere, isn't one: {nothing}"
            );
        }
    }
}
