//! One round of asking fwupd, made of what it answered as plain
//! values, and what the daemon keeps of its answers from one round to
//! the next: an ask that fails says nothing of its device, so the last
//! real answer stands in its record, and a failure the journal has
//! said isn't said again while it lasts. Apart from the records its
//! parent makes of what one ask said; this is what orders the asks
//! and what outlasts them. main.rs holds the bus alone (`Asked`).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicU64;

use serde_json::Value;

use super::{
    NOTHING_TO_DO, Offered, declined, history, host, is_no_history, shown_to_its_asker,
    takes_updates, unknown_first,
};

/// What a call of fwupd's failed with: its error's name on the bus,
/// none for one fwupd never sent, and its words.
pub type Failed = (Option<String>, String);

/// What the bus gave for an ask of what fwupd offers a device: the
/// newest release it listed, none where it listed none, or how the
/// ask failed.
pub type Heard = Result<Option<Value>, Failed>;

/// fwupd as one round asks it, each answer as plain JSON. The daemon
/// answers these from the system bus and a case from what it was
/// given, so every step between the bus and the records is reached by
/// a case: made round the bus calls, the steps of a round could be
/// dropped, turned round or handed the wrong thing with every case
/// green (three councils, 2026-12-11).
pub trait Asked {
    /// Each attribute its security level is made of.
    fn attributes(&self) -> Result<Vec<Value>, Failed>;
    /// One of its properties that is text, none where it has none.
    fn property(&self, name: &str) -> Option<String>;
    /// Tells it its asker shows a held device (`SHOWS_PROBLEMS`).
    fn told(&self) -> Result<(), Failed>;
    /// Each device it knows.
    fn devices(&self) -> Result<Vec<Value>, Failed>;
    /// The newest release it offers the device `id`.
    fn upgrades(&self, id: &str) -> Heard;
    /// Each update it keeps in its history.
    fn history(&self) -> Result<Vec<Value>, Failed>;
}

/// What fwupd said to one round: the records its answers make, and
/// whether it `listed` its devices. A round it failed to list them
/// for makes the host's record alone, which is some answer and not an
/// empty one, yet speaks of no device.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub records: Vec<Value>,
    pub listed: bool,
}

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

/// Another program's words as one line of the journal: each control
/// character escaped, so a line break in fwupd's words begins no line
/// of its own, which the journal would take at whatever priority it
/// opened with. Quotes are left as they are, which `escape_debug`
/// turned to `\'` in every name fwupd quotes (a council, 2026-12-11).
fn one_line(words: &str) -> String {
    let mut said = String::with_capacity(words.len());
    for letter in words.chars() {
        if letter.is_control() {
            said.extend(letter.escape_default());
        } else {
            said.push(letter);
        }
    }
    said
}

/// Which ask of a round failed, a device's by its id.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Ask {
    Attributes,
    Told,
    Devices,
    Offer(String),
    History,
}

/// A failure the journal says once: the ask, and its error's name on
/// the bus, "" for one fwupd never sent.
type Failure = (Ask, String);

/// The failures of one round, beside those the journal has `said`
/// before it, and the journal's lines for the ones it hasn't.
struct Failures {
    said: BTreeSet<Failure>,
    seen: BTreeSet<Failure>,
    lines: Vec<String>,
}

impl Failures {
    /// Notes that `ask` failed, with the journal's `line` for it by
    /// its words where no round before said it. The error's name goes
    /// before its words, where fwupd sent one that isn't the words.
    fn note(&mut self, ask: Ask, failed: &Failed, line: impl FnOnce(&str) -> String) {
        let (name, words) = failed;
        let why = match name {
            Some(name) if name != words => format!("{name}: {words}"),
            _ => words.clone(),
        };
        let failure = (ask, name.clone().unwrap_or_default());
        let first = !self.said.contains(&failure);
        if self.seen.insert(failure) && first {
            self.lines.push(line(&one_line(&why)));
        }
    }

    /// What the journal has said as the round ends, and its lines. A
    /// failure is forgotten by a round whose ask didn't fail so, and
    /// said again when it comes back. A round that `listed` no devices
    /// asked nothing of any, nor for the history, so what was said of
    /// those stands.
    fn ended(self, listed: bool) -> (BTreeSet<Failure>, Vec<String>) {
        let Self {
            said,
            mut seen,
            lines,
        } = self;
        if !listed {
            let unasked = |(ask, _): &Failure| matches!(ask, Ask::Offer(_) | Ask::History);
            seen.extend(said.into_iter().filter(unasked));
        }
        (seen, lines)
    }
}

/// What the daemon keeps of fwupd's answers from one round to the next.
#[derive(Default)]
pub struct Answers {
    /// Each device's last real answer, by its id: the version it was
    /// given of, the update, and fwupd's words for offering none.
    last: BTreeMap<String, (Value, Value, Value)>,
    /// The failures the journal has said that the last round to make
    /// their ask met again.
    said: BTreeSet<Failure>,
    /// The problem bits fwupd has named that the daemon's table
    /// doesn't know, kept so the journal says each once and not at
    /// every round.
    unknown: AtomicU64,
}

impl Answers {
    /// Asks `fwupd` one round and makes every record of its answers,
    /// the host's first, a device whose ask went unanswered carrying
    /// its last real answer (`carry`); with the journal's lines for
    /// what failed, each said once for as long as its ask fails so
    /// (`Failures`), and for a problem the daemon's table doesn't know.
    ///
    /// An fwupd with no devices answers the ask for them with its
    /// nothing-to-do and not with none listed
    /// (`fu_engine_get_devices`, fwupd's source read 2026-12-11):
    /// that is a list of none, and no failure. Taken as one, a
    /// machine fwupd knows no device of wrote the failed listing's
    /// line at every round, and the last device gone was never read
    /// (a council, 2026-12-11). Any other error is a list unread: the
    /// host's record goes back alone and unlisted, so no install is
    /// judged by it, nothing more is asked, and no answer kept is
    /// forgotten, which `carry` over the host alone would do.
    pub fn round(&mut self, fwupd: &impl Asked) -> (Said, Vec<String>) {
        let mut failures = Failures {
            said: std::mem::take(&mut self.said),
            seen: BTreeSet::new(),
            lines: Vec::new(),
        };
        // What the level is made of; an fwupd that can't say has none.
        let attributes = fwupd.attributes().unwrap_or_else(|failed| {
            failures.note(Ask::Attributes, &failed, |why| {
                format!("fwupd couldn't say its security attributes: {why}")
            });
            Vec::new()
        });
        let text = |name: &str| fwupd.property(name);
        let mut records = vec![host(
            text("HostSecurityId").as_deref(),
            &attributes,
            text("HostProduct").as_deref(),
            text("DaemonVersion").as_deref(),
        )];
        // Told each round, since fwupd keeps it by the connection's
        // name and forgets it when fwupd starts again. One that won't
        // take it answers that a device it holds back has nothing,
        // which is then no answer.
        let told = fwupd.told();
        if let Err(failed) = &told {
            failures.note(Ask::Told, failed, |why| {
                format!("fwupd wasn't told a held update is shown, so none is known of one: {why}")
            });
        }
        let devices = match fwupd.devices() {
            Ok(devices) => devices,
            Err((Some(name), _)) if name == NOTHING_TO_DO => Vec::new(),
            Err(failed) => {
                failures.note(Ask::Devices, &failed, |why| {
                    format!("fwupd didn't list its devices, so Firmware lists none: {why}")
                });
                let listed = false;
                let (said, lines) = failures.ended(listed);
                self.said = said;
                return (Said { records, listed }, lines);
            }
        };
        let offers = self.offers(fwupd, &devices, told.is_ok(), &mut failures);
        // fwupd answers an empty history with an error of its own,
        // which is no history. Any other is a history unread: read as
        // none in silence, an update waiting for the restart went from
        // the list with no word why (a council, 2026-12-11).
        let entries = match fwupd.history() {
            Ok(entries) => entries,
            Err((Some(name), _)) if is_no_history(&name) => Vec::new(),
            Err(failed) => {
                failures.note(Ask::History, &failed, |why| {
                    format!("fwupd's history wasn't read, so no update waiting is known: {why}")
                });
                Vec::new()
            }
        };
        records.extend(super::records(&devices, &offers, &history(&entries)));
        self.carry(&mut records);
        let listed = true;
        let (said, lines) = failures.ended(listed);
        self.said = said;
        (Said { records, listed }, lines)
    }

    /// What fwupd offers each of `devices` that takes updates, by its
    /// id, asked one by one; `told` is whether fwupd took that its
    /// asker shows a held device, without which what it answers of a
    /// hidden one is no answer (`offered`). An ask that failed is
    /// noted among `failures`, but fwupd's own nothing-to-do: it is an
    /// answer, and where fwupd wasn't told, the line for that says so
    /// already. A failed ask left no trace before: its words went into
    /// a record's drawer, of a device still listed, and under an fwupd
    /// that fails every ask the headline read "up to date" over a
    /// silent journal (a council, 2026-12-11).
    fn offers(
        &self,
        fwupd: &impl Asked,
        devices: &[Value],
        told: bool,
        failures: &mut Failures,
    ) -> BTreeMap<String, Offered> {
        let mut offers = BTreeMap::new();
        for device in devices {
            let Some(id) = device["DeviceId"].as_str() else {
                continue;
            };
            for bit in unknown_first(device["Problems"].as_u64(), &self.unknown) {
                failures.lines.push(format!(
                    "fwupd names a problem this daemon's table doesn't know, bit {bit}, of \
                     device {id:?}: said as problem-{bit} where its device is listed, and a \
                     hidden device fwupd knows no firmware for is left off the list for it; \
                     PROBLEMS in firmware.rs wants the bit's name from this fwupd's \
                     FwupdDeviceProblem"
                ));
            }
            let flags = device["Flags"].as_u64();
            // fwupd offers only a device that takes updates anything.
            if !takes_updates(flags) {
                continue;
            }
            let heard = fwupd.upgrades(id);
            if let Err(failed) = &heard
                && failed.0.as_deref() != Some(NOTHING_TO_DO)
            {
                failures.note(Ask::Offer(id.to_owned()), failed, |why| {
                    format!(
                        "fwupd left the ask of what it offers device {id:?} unanswered, so \
                         its last answer stands where it gave one: {why}"
                    )
                });
            }
            offers.insert(id.to_owned(), offered(told, flags, heard));
        }
        offers
    }

    /// Carries each device's last real answer into the record of one
    /// whose ask went unanswered, and keeps the real answers among
    /// `records` for the next round. An ask that fails says nothing of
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
    /// what fwupd lists.
    fn carry(&mut self, records: &mut [Value]) {
        let mut kept = BTreeMap::new();
        for record in records.iter_mut() {
            let Some(id) = record["id"].as_str().map(str::to_owned) else {
                continue;
            };
            let version = record["version"].clone();
            if record["unanswered"] == true {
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
    }
}

/// An fwupd a case answers for, as a round asks it.
#[cfg(test)]
pub(crate) mod standing_in {
    use std::cell::RefCell;
    use std::collections::BTreeMap;

    use serde_json::Value;

    use super::{Asked, Failed, Heard};

    /// What it answers each ask of a round, and the asks made of it,
    /// in order, a device's by its id.
    pub(crate) struct Fwupd {
        pub attributes: Result<Vec<Value>, Failed>,
        pub told: Result<(), Failed>,
        pub devices: Result<Vec<Value>, Failed>,
        pub offers: BTreeMap<String, Heard>,
        pub history: Result<Vec<Value>, Failed>,
        pub asked: RefCell<Vec<String>>,
    }

    impl Fwupd {
        /// One that lists `devices`, takes what it is told, offers
        /// none anything and keeps no history.
        pub(crate) fn listing(devices: &[Value]) -> Self {
            Self {
                attributes: Ok(Vec::new()),
                told: Ok(()),
                devices: Ok(devices.to_vec()),
                offers: BTreeMap::new(),
                history: Ok(Vec::new()),
                asked: RefCell::new(Vec::new()),
            }
        }

        /// The same, offered `heard` for the device `id`.
        pub(crate) fn offering(mut self, id: &str, heard: Heard) -> Self {
            self.offers.insert(id.to_owned(), heard);
            self
        }

        fn noted(&self, ask: &str) {
            self.asked.borrow_mut().push(ask.to_owned());
        }
    }

    impl Asked for Fwupd {
        fn attributes(&self) -> Result<Vec<Value>, Failed> {
            self.noted("GetHostSecurityAttrs");
            self.attributes.clone()
        }

        /// Each property as its own name, so a record says which went
        /// where.
        fn property(&self, name: &str) -> Option<String> {
            Some(name.to_owned())
        }

        fn told(&self) -> Result<(), Failed> {
            self.noted("SetFeatureFlags");
            self.told.clone()
        }

        fn devices(&self) -> Result<Vec<Value>, Failed> {
            self.noted("GetDevices");
            self.devices.clone()
        }

        fn upgrades(&self, id: &str) -> Heard {
            self.noted(&format!("GetUpgrades {id}"));
            self.offers.get(id).cloned().unwrap_or(Ok(None))
        }

        fn history(&self) -> Result<Vec<Value>, Failed> {
            self.noted("GetHistory");
            self.history.clone()
        }
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::super::{Declined, records};
    use super::standing_in::Fwupd;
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

    /// A device as fwupd lists one that takes updates, at a version.
    fn device(id: &str, version: &str) -> Value {
        json!({ "DeviceId": id, "Name": "System Firmware", "Version": version,
            "Flags": 1u64 << 1 })
    }

    /// An ask that failed with an error of this name, none for one
    /// fwupd never sent, and these words.
    fn failed<T>(name: Option<&str>, words: &str) -> Result<T, Failed> {
        Err((name.map(str::to_owned), words.to_owned()))
    }

    const INTERNAL: Option<&str> = Some("org.freedesktop.fwupd.Internal");

    #[test]
    fn a_round_asks_in_order_and_makes_the_host_then_each_device_of_its_answers() {
        let pin = json!({ "DeviceId": "p1", "Name": "A pin", "Flags": 1u64 });
        let devices = [device("b10", "1.12.0"), pin, json!({ "Name": "No id" })];
        let release = json!({ "Version": "1.13.0" });
        let entry = json!({ "DeviceId": "b10", "UpdateState": 2u64, "Modified": 5u64 });
        let mut fwupd = Fwupd::listing(&devices).offering("b10", Ok(Some(release.clone())));
        let attributes = vec![json!({ "AppstreamId": "org.fwupd.hsi.Tpm", "HsiLevel": 1 })];
        fwupd.attributes = Ok(attributes.clone());
        fwupd.history = Ok(vec![entry.clone()]);
        let (said, lines) = Answers::default().round(&fwupd);
        assert_eq!(
            *fwupd.asked.borrow(),
            [
                "GetHostSecurityAttrs",
                "SetFeatureFlags",
                "GetDevices",
                "GetUpgrades b10",
                "GetHistory"
            ],
            "what a round asks, in order: nothing of a device that takes no updates"
        );
        let named = host(
            Some("HostSecurityId"),
            &attributes,
            Some("HostProduct"),
            Some("DaemonVersion"),
        );
        let offers = BTreeMap::from([("b10".to_owned(), Ok(Some(release)))]);
        let mut made = vec![named];
        made.extend(records(&devices, &offers, &history(&[entry])));
        assert_eq!(
            (said.records.len(), said, lines),
            (
                3,
                Said {
                    records: made,
                    listed: true
                },
                Vec::new()
            ),
            "the host by its own properties and attributes, then each device with what \
             it was offered and its history, listed, with nothing for the journal"
        );
    }

    #[test]
    fn an_fwupd_with_no_devices_lists_none_and_one_that_wont_list_them_is_unlisted() {
        let bare = host(
            Some("HostSecurityId"),
            &[],
            Some("HostProduct"),
            Some("DaemonVersion"),
        );
        let mut none = Fwupd::listing(&[]);
        none.devices = failed(Some(NOTHING_TO_DO), "No detected devices");
        let mut answers = Answers::default();
        let listed = Said {
            records: vec![bare.clone()],
            listed: true,
        };
        assert_eq!(
            [answers.round(&none), answers.round(&none)],
            [(listed.clone(), Vec::new()), (listed, Vec::new())],
            "fwupd's nothing-to-do for its devices, twice: the host alone, listed, and \
             no line"
        );
        let mut wont = Fwupd::listing(&[]);
        wont.devices = failed(INTERNAL, "no\nreply 'now'");
        let unlisted = Said {
            records: vec![bare],
            listed: false,
        };
        let line = "fwupd didn't list its devices, so Firmware lists none: \
                    org.freedesktop.fwupd.Internal: no\\nreply 'now'";
        assert_eq!(
            [answers.round(&wont), answers.round(&wont)],
            [
                (unlisted.clone(), vec![line.to_owned()]),
                (unlisted.clone(), Vec::new())
            ],
            "a listing that failed, twice: the host alone, unlisted, and one line that \
             names the error, its line break escaped and its quotes left"
        );
        assert_eq!(
            *wont.asked.borrow(),
            [
                "GetHostSecurityAttrs",
                "SetFeatureFlags",
                "GetDevices",
                "GetHostSecurityAttrs",
                "SetFeatureFlags",
                "GetDevices"
            ],
            "a round whose listing failed asks nothing after it"
        );
        wont.devices = failed(None, "timed out");
        let lines = |said: (Said, Vec<String>)| said.1.len();
        assert_eq!(
            [
                lines(answers.round(&wont)),
                lines(answers.round(&none)),
                lines(answers.round(&wont))
            ],
            [1, 0, 1],
            "how many lines: a failure of another name, a listing of none, and the \
             failure come back after it"
        );
    }

    #[test]
    fn a_failed_listing_forgets_no_answer_and_a_listing_of_none_forgets_each() {
        let held = json!({ "Version": "1.13.0" });
        let devices = [device("b10", "1.12.0")];
        let offering = Fwupd::listing(&devices).offering("b10", Ok(Some(held)));
        let slow = Fwupd::listing(&devices).offering("b10", failed(None, "no reply"));
        let mut wont = Fwupd::listing(&[]);
        wont.devices = failed(INTERNAL, "busy");
        let mut none = Fwupd::listing(&[]);
        none.devices = failed(Some(NOTHING_TO_DO), "No detected devices");
        let carried = |answers: &mut Answers, lost: &Fwupd| {
            answers.round(&offering);
            answers.round(lost);
            let (said, _) = answers.round(&slow);
            said.records[1]["update"]["version"].clone()
        };
        assert_eq!(
            [
                carried(&mut Answers::default(), &wont),
                carried(&mut Answers::default(), &none)
            ],
            [json!("1.13.0"), Value::Null],
            "the update a slow ask carries after a round that failed to list the \
             devices, and after one that listed none"
        );
    }

    #[test]
    fn a_hidden_devices_nothing_is_no_answer_from_an_fwupd_that_wasnt_told() {
        let mut hidden = device("b10", "1.12.0");
        hidden["Flags"] = json!(1u64 << 37);
        let nothing = || failed(Some(NOTHING_TO_DO), "is not updatable");
        let unanswered = |fwupd: &Fwupd| {
            let (said, lines) = Answers::default().round(fwupd);
            (said.records[1]["unanswered"].clone(), lines.len())
        };
        let told = Fwupd::listing(std::slice::from_ref(&hidden)).offering("b10", nothing());
        let mut untold = Fwupd::listing(&[hidden]).offering("b10", nothing());
        untold.told = failed(INTERNAL, "no");
        assert_eq!(
            [unanswered(&told), unanswered(&untold)],
            [(json!(false), 0), (json!(true), 1)],
            "whether a hidden device's nothing-to-do went unanswered, and how many \
             lines, from an fwupd told its asker shows it and from one that wasn't"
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

    // Said once a name however many devices fail so, the journal
    // named the first device of an fwupd that answered none; and
    // cleared only by a round every record of was answered, one
    // device that never answered kept every later failure of that
    // name unsaid for the daemon's life, as a hidden device did under
    // an fwupd that wasn't told (a council, 2026-12-11).
    #[test]
    fn a_failed_ask_is_said_once_a_device_and_name_for_as_long_as_it_fails_so() {
        let devices = [device("a1", "1"), device("b2", "1"), device("c3", "1")];
        let round = |answers: &mut Answers, heard: [Heard; 3]| {
            let [a1, b2, c3] = heard;
            let fwupd = Fwupd::listing(&devices)
                .offering("a1", a1)
                .offering("b2", b2)
                .offering("c3", c3);
            answers.round(&fwupd).1
        };
        let internal = || failed(INTERNAL, "no reply");
        let unnamed = || failed(None, "timed out");
        let nothing = || failed(Some(NOTHING_TO_DO), "none");
        let mut answers = Answers::default();
        assert_eq!(
            round(&mut answers, [internal(), Ok(None), Ok(None)]),
            [
                "fwupd left the ask of what it offers device \"a1\" unanswered, so its last \
                 answer stands where it gave one: org.freedesktop.fwupd.Internal: no reply"
            ],
            "the journal's line for the first ask an error left unanswered"
        );
        let said = |answers: &mut Answers, heard: [Heard; 3]| round(answers, heard).len();
        assert_eq!(
            [
                said(&mut answers, [internal(), internal(), Ok(None)]),
                said(&mut answers, [internal(), internal(), Ok(None)]),
                said(&mut answers, [internal(), Ok(None), internal()]),
                said(&mut answers, [internal(), internal(), Ok(None)]),
                said(&mut answers, [unnamed(), internal(), Ok(None)]),
                said(&mut answers, [internal(), internal(), Ok(None)]),
                said(&mut answers, [nothing(), internal(), internal()]),
            ],
            [1, 0, 1, 1, 1, 1, 1],
            "how many lines, the first device failing throughout: a second device \
             fails the same way, both do again, a third does as the second answers, \
             the second fails again, the first fails with no name, then by its first \
             name again, then answers nothing-to-do as the third fails"
        );
        let mut wont = Fwupd::listing(&[]);
        wont.devices = failed(INTERNAL, "busy");
        assert_eq!(
            [
                answers.round(&wont).1.len(),
                said(&mut answers, [nothing(), internal(), internal()]),
            ],
            [1, 0],
            "how many lines: a round that failed to list the devices, which asked \
             nothing of any, and one after it whose asks fail as before it"
        );
    }

    #[test]
    fn each_failure_of_a_rounds_own_asks_and_an_unknown_problem_is_said_once() {
        let mut odd = device("b10", "1.12.0");
        odd["Problems"] = json!(1u64 << 40);
        let mut fwupd = Fwupd::listing(&[odd]);
        fwupd.attributes = failed(INTERNAL, "a");
        fwupd.told = failed(INTERNAL, "b");
        fwupd.history = failed(INTERNAL, "c");
        let mut answers = Answers::default();
        let (said, first) = answers.round(&fwupd);
        let starts: Vec<&str> = first
            .iter()
            .map(|line| line.split_at(line.find(':').unwrap_or(line.len())).0)
            .collect();
        assert_eq!(
            (starts, said.listed, said.records.len()),
            (
                vec![
                    "fwupd couldn't say its security attributes",
                    "fwupd wasn't told a held update is shown, so none is known of one",
                    "fwupd names a problem this daemon's table doesn't know, bit 40, of \
                     device \"b10\"",
                    "fwupd's history wasn't read, so no update waiting is known",
                ],
                true,
                2
            ),
            "each line's opening for a round whose attributes, telling and history \
             failed over a device with a problem unknown, which is listed all the same"
        );
        assert_eq!(
            answers.round(&fwupd).1,
            Vec::<String>::new(),
            "none is said again while each fails the same way"
        );
        fwupd.history = failed(Some(NOTHING_TO_DO), "No history");
        assert_eq!(
            answers.round(&fwupd).1,
            Vec::<String>::new(),
            "fwupd's nothing-to-do for its history is no history, and no failure"
        );
        fwupd.history = failed(INTERNAL, "c");
        assert_eq!(
            answers.round(&fwupd).1.len(),
            1,
            "a history unread is said again once fwupd answered that it keeps none"
        );
    }
}
