//! What an ask of what fwupd offers a device came to, and what the
//! daemon keeps of fwupd's answers from one ask to the next: an ask
//! that fails says nothing of its device, so the last real answer
//! stands in its record. Apart from the records its parent makes of
//! what one ask said; this is what outlasts an ask.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use super::{NOTHING_TO_DO, Offered, declined, shown_to_its_asker};

/// What the bus gave for an ask of what fwupd offers a device: the
/// newest release it listed, none where it listed none, or an error
/// by its name on the bus, none for one fwupd never sent, and its
/// words.
pub type Heard = Result<Option<Value>, (Option<String>, String)>;

/// What a device is offered by what was `heard` of it, where `told` is
/// whether fwupd took that its asker shows a held device and `flags`
/// are the device's (`shown_to_its_asker`, `declined`). Here and not
/// round the bus call, where no case reached it: with the device
/// taken as shown there, or `told` turned round, a hidden device's
/// held update read as none and every case stayed green (a council,
/// 2026-12-11).
pub fn offered(told: bool, flags: Option<u64>, heard: Heard) -> Offered {
    let shown = shown_to_its_asker(told, flags);
    heard.map_err(|(error, why)| declined(error.as_deref(), why, shown))
}

/// What the daemon keeps of fwupd's answers from one ask to the next.
#[derive(Default)]
pub struct Answers {
    /// Each device's last real answer, by its id: the version it was
    /// given of, the update, and fwupd's words for offering none.
    last: BTreeMap<String, (Value, Value, Value)>,
    /// The errors an ask went unanswered with that the journal has
    /// said, by their names on the bus, "" for one fwupd never sent.
    said: BTreeSet<String>,
}

impl Answers {
    /// Carries each device's last real answer into the record of one
    /// whose ask went unanswered, and keeps the real answers among
    /// `records` for the next ask. An ask that fails says nothing of
    /// the device, so what fwupd last said of it stands: the rows read
    /// a failed ask as a sign of their own once, a device kept on the
    /// list or put on it by how fwupd fared, and each such rule made a
    /// row come and go with fwupd's health, a lesser twin or an
    /// up-to-date device listed for as long as it was slow (two
    /// councils, 2026-12-11). The record still says `unanswered`.
    ///
    /// An answer is carried only to the version it was given of: once
    /// an update goes in, what was offered before says nothing of what
    /// is now. One with no answer to carry reads as fwupd's failure
    /// left it, nothing offered and the failure's words. A device gone
    /// from the records is forgotten, so what is kept is bounded by
    /// what fwupd lists. Once every ask of a round is answered, an
    /// error said before is said again when it comes back
    /// (`unanswered_first`).
    pub fn carry(&mut self, records: &mut [Value]) {
        let mut kept = BTreeMap::new();
        let mut all = true;
        for record in records.iter_mut() {
            let Some(id) = record["id"].as_str().map(str::to_owned) else {
                continue;
            };
            let version = record["version"].clone();
            if record["unanswered"] == true {
                all = false;
                let last = self.last.remove(&id).filter(|(of, ..)| *of == version);
                if let Some((of, update, none)) = last {
                    record["update"] = update.clone();
                    record["no_update"] = none.clone();
                    kept.insert(id, (of, update, none));
                }
            } else {
                let (update, none) = (record["update"].clone(), record["no_update"].clone());
                kept.insert(id, (version, update, none));
            }
        }
        self.last = kept;
        if all {
            self.said.clear();
        }
    }

    /// The journal's line for an ask of what `id` is offered that went
    /// unanswered, by what was `heard`, none where it was answered or
    /// an error of that name was said before. A failed ask left no
    /// trace: its words went into a record's drawer, of a device still
    /// listed, and under an fwupd that fails every ask the headline
    /// read "up to date" over a silent journal (a council,
    /// 2026-12-11). Said once a name for as long as asks go
    /// unanswered (`carry`), and not each minute. fwupd's own
    /// nothing-to-do is never said: it is an answer, and where fwupd
    /// wasn't told its asker shows a held device, the line for that
    /// says so already.
    pub fn unanswered_first(&mut self, id: &str, heard: &Heard) -> Option<String> {
        let (error, why) = heard.as_ref().err()?;
        let name = error.as_deref().unwrap_or("");
        (name != NOTHING_TO_DO && self.said.insert(name.to_owned())).then(|| {
            format!(
                "fwupd left the ask of what it offers device {id:?} unanswered, so its last \
                 answer stands where it gave one: {why}"
            )
        })
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::Declined;
    use super::*;

    #[test]
    fn what_is_heard_of_a_device_is_what_it_is_offered_by_whether_it_was_shown() {
        let why = || "said".to_owned();
        let nothing = || Err((Some(NOTHING_TO_DO.to_owned()), why()));
        let (hidden, plain) = (Some(1 | 1 << 37), Some(1 << 1));
        assert_eq!(
            [
                offered(true, hidden, nothing()),
                offered(false, hidden, nothing()),
                offered(false, plain, nothing()),
                offered(true, hidden, Err((None, why()))),
                offered(false, hidden, Ok(None)),
            ],
            [
                Err(Declined::Nothing(why())),
                Err(Declined::Unanswered(why())),
                Err(Declined::Nothing(why())),
                Err(Declined::Unanswered(why())),
                Ok(None),
            ],
            "what is offered by fwupd's nothing-to-do of a hidden device told then untold, \
             of a plain one untold, by a bus that failed, and by no release listed"
        );
        let release = json!({"Version": "1.3.0"});
        assert_eq!(
            offered(false, hidden, Ok(Some(release.clone()))),
            Ok(Some(release)),
            "a release listed is the one offered"
        );
    }

    /// A device's record as an ask that went unanswered leaves it.
    fn slow(id: &str, version: &str) -> Value {
        json!({"kind": "firmware", "id": id, "version": version, "update": null,
            "no_update": "no reply in time", "unanswered": true})
    }

    /// A device's record as an answer leaves it, with the update
    /// offered and fwupd's words for offering none.
    fn answered(id: &str, version: &str, update: &Value, none: &Value) -> Value {
        json!({"kind": "firmware", "id": id, "version": version, "update": update,
            "no_update": none, "unanswered": false})
    }

    #[test]
    fn an_unanswered_ask_carries_the_last_answer_given_of_the_same_version() {
        let host = json!({"key": "firmware:host", "kind": "firmware"});
        let (held, none) = (json!({"version": "1.3.0"}), json!("No releases found"));
        let mut answers = Answers::default();
        let mut never = [host.clone(), slow("a1", "1.2.0")];
        answers.carry(&mut never);
        assert_eq!(
            never,
            [host.clone(), slow("a1", "1.2.0")],
            "one never answered is left as its failure left it, and the host's as it was"
        );
        let real = [
            host,
            answered("a1", "1.2.0", &held, &Value::Null),
            answered("b2", "0.9", &Value::Null, &none),
            answered("c3", "7", &held, &Value::Null),
        ];
        let mut given = real.clone();
        answers.carry(&mut given);
        assert_eq!(given, real, "a real answer is left as it was given");
        for round in ["first", "second"] {
            let mut failed = [slow("a1", "1.2.0"), slow("b2", "0.9"), slow("c3", "8")];
            answers.carry(&mut failed);
            let mut carried = [slow("a1", "1.2.0"), slow("b2", "0.9"), slow("c3", "8")];
            carried[0]["update"] = held.clone();
            carried[0]["no_update"] = Value::Null;
            carried[1]["no_update"] = none.clone();
            assert_eq!(
                failed, carried,
                "the {round} ask unanswered in a row: an update held and fwupd's words for \
                 none are carried, the mark kept, and one whose version moved since is not"
            );
        }
        let mut back = [slow("c3", "7")];
        answers.carry(&mut back);
        assert_eq!(
            back,
            [slow("c3", "7")],
            "an answer dropped as its version moved isn't carried once the version is back"
        );
        answers.carry(&mut [slow("b2", "0.9")]);
        let mut returned = [slow("a1", "1.2.0")];
        answers.carry(&mut returned);
        assert_eq!(
            returned,
            [slow("a1", "1.2.0")],
            "a device gone from one ask's records has no answer kept for its return"
        );
    }

    #[test]
    fn an_ask_left_unanswered_is_said_once_an_errors_name_until_all_are_answered() {
        let failed =
            |name: Option<&str>| -> Heard { Err((name.map(str::to_owned), "no reply".to_owned())) };
        let internal = Some("org.freedesktop.fwupd.Internal");
        let mut answers = Answers::default();
        assert_eq!(
            answers.unanswered_first("a1", &failed(internal)).as_deref(),
            Some(
                "fwupd left the ask of what it offers device \"a1\" unanswered, so its last \
                 answer stands where it gave one: no reply"
            ),
            "the journal's line for the first ask an error left unanswered"
        );
        let mut said = |id: &str, heard: &Heard| answers.unanswered_first(id, heard).is_some();
        assert_eq!(
            [
                said("b2", &failed(internal)),
                said("b2", &failed(None)),
                said("a1", &failed(None)),
                said("a1", &failed(Some(NOTHING_TO_DO))),
                said("a1", &Ok(None)),
                said("a1", &failed(Some("org.freedesktop.DBus.Error.NoReply"))),
            ],
            [false, true, false, false, false, true],
            "whether a line is said: the same error of another device, one with no name, \
             that again, fwupd's nothing-to-do, an answer, and an error of another name"
        );
        answers.carry(&mut [slow("a1", "1")]);
        assert!(
            answers.unanswered_first("a1", &failed(internal)).is_none(),
            "an error said stays said while an ask of the round went unanswered"
        );
        answers.carry(&mut [answered("a1", "1", &Value::Null, &Value::Null)]);
        assert!(
            answers.unanswered_first("a1", &failed(internal)).is_some(),
            "an error said is said again once every ask of a round was answered"
        );
    }
}
