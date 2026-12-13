//! How long each machine that couldn't take what it was given waits,
//! how each failure and each taking moves that, and the file in the
//! state folder that keeps it through a restart, so a switch
//! restarting pineapple doesn't begin each wait again from a minute.
//!
//! A machine waits by its name in its realm ([`Place`]): mycelium
//! gives a name to one realm alone, so a name two realms list is one
//! machine with a node in each or two machines, and nothing here
//! tells which. What one realm's node answers so moves no wait of
//! the same name in another.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::Path;

use serde_json::{Value, json};

use super::{AGAIN_MOST_MS, AGAIN_MS, Carrier, Failed, Gift};

/// The file under the state folder where how long each machine waits is
/// kept, so a restart takes each wait up where it stood.
pub const WAITS: &str = "carry-waits.json";

/// A machine as its waits tell it from every other: its name, and the
/// realm it is asked in, none for mycelium's own default.
pub type Place<'a> = (&'a str, Option<&'a str>);

/// A [`Place`] as the carrier keeps it.
pub(super) type Key = (String, Option<String>);

/// `machine` as the carrier keeps it.
pub(super) fn keyed((machine, realm): Place<'_>) -> Key {
    (machine.to_owned(), realm.map(str::to_owned))
}

/// The waits `kept` names, a file's list of machines by name, as
/// those of `realm`; none of one that can't be read whole.
fn read_in(kept: &Value, realm: Option<&str>) -> Vec<(Key, Waiting)> {
    let machines = kept.as_object().into_iter().flatten();
    machines
        .filter_map(|(machine, waiting)| Some((keyed((machine, realm)), Waiting::read(waiting)?)))
        .collect()
}

/// A machine that couldn't take what it was given, waiting to be tried
/// again.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Waiting {
    /// When it last failed anything, in milliseconds: nothing is tried
    /// there within a minute of it, and a standing stop no later.
    pub(super) failed_at: u64,
    /// When it last failed a resume or an end, in milliseconds, which
    /// the wait for those it has failed counts from.
    pub(super) backed_from: u64,
    /// How long those wait from then, in milliseconds, doubled each time
    /// one it failed before never runs there again. A stop the machine
    /// failed, a minute apart, leaves it as it is; a record its node
    /// refused, a stop's as any, cuts it back to the minute.
    pub(super) wait: u64,
    /// The stops whose resume or end it has failed, by name, which share
    /// the wait; one not among them waits only the minute.
    pub(super) tried: BTreeSet<String>,
}

impl Waiting {
    /// The wait as the state folder keeps it, or none where it can't be
    /// read whole.
    fn read(kept: &Value) -> Option<Self> {
        Some(Self {
            failed_at: kept["failed_at"].as_u64()?,
            backed_from: kept["backed_from"].as_u64()?,
            wait: kept["wait"].as_u64()?.clamp(AGAIN_MS, AGAIN_MOST_MS),
            tried: kept["tried"]
                .as_array()?
                .iter()
                .filter_map(|name| name.as_str().map(str::to_owned))
                .collect(),
        })
    }

    /// The wait as the state folder keeps it.
    fn kept(&self) -> Value {
        json!({
            "failed_at": self.failed_at,
            "backed_from": self.backed_from,
            "wait": self.wait,
            "tried": self.tried,
        })
    }
}

impl Carrier {
    /// A carrier taking up the waits [`Carrier::keep`] left under `state`,
    /// so a restart doesn't try every machine gone at once and begin its
    /// wait again from a minute. A machine whose wait can't be read whole
    /// waits on nothing, as it would with nothing kept, and one whose last
    /// failure reads later than `at`, as after the clock stepped back, is
    /// read as failing at `at`, keeping how long its wait had grown.
    /// The file lists the machines of no realm under `machines`, as it
    /// did before a wait was kept by realm, and each realm's under its
    /// name in `realms`: a wait kept before then is read as one of no
    /// realm, so a machine listed in a realm is tried at once after
    /// the switch that brought this, as with nothing kept.
    ///
    /// # Errors
    ///
    /// When the file is there but can't be read, or isn't JSON.
    pub fn kept(state: &Path, at: u64) -> io::Result<Self> {
        let text = match fs::read_to_string(state.join(WAITS)) {
            Ok(text) => text,
            // None kept yet, as before any machine first failed, is none
            // waiting.
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(Self::default());
            }
            Err(error) => return Err(error),
        };
        let kept: Value = serde_json::from_str(&text).map_err(io::Error::other)?;
        let mut again: BTreeMap<Key, Waiting> =
            read_in(&kept["machines"], None).into_iter().collect();
        for (realm, machines) in kept["realms"].as_object().into_iter().flatten() {
            again.extend(read_in(machines, Some(realm)));
        }
        let mut carrier = Self {
            on_disk: again.clone(),
            again,
            ..Self::default()
        };
        carrier.read_as_now(at);
        Ok(carrier)
    }

    /// Keeps how long each machine waits under `state`, for
    /// [`Carrier::kept`] to take up after a restart, when it has changed
    /// since it was last kept.
    ///
    /// # Errors
    ///
    /// When the file can't be written; it's tried again at the next call.
    pub fn keep(&mut self, state: &Path) -> io::Result<()> {
        if self.again == self.on_disk {
            return Ok(());
        }
        let mut machines = serde_json::Map::new();
        let mut realms: BTreeMap<&str, serde_json::Map<String, Value>> = BTreeMap::new();
        for ((machine, realm), waiting) in &self.again {
            let listed = match realm {
                Some(realm) => realms.entry(realm).or_default(),
                None => &mut machines,
            };
            listed.insert(machine.clone(), waiting.kept());
        }
        let kept = json!({ "machines": machines, "realms": realms });
        let path = state.join(WAITS);
        let written = path.with_extension("new");
        fs::write(&written, format!("{kept:#}\n"))?;
        fs::rename(&written, &path)?;
        self.on_disk = self.again.clone();
        Ok(())
    }
}

impl Carrier {
    /// When `machine`, which couldn't take what it was given, may be tried
    /// again with `gift` of the stop kept under `name`, in milliseconds: a
    /// minute after it last failed anything for a standing stop, or for a
    /// resume or an end it has never failed there, and for one it has
    /// failed that minute or the shared wait, whichever ends later, and
    /// at least a minute after the stop last couldn't start here for it
    /// or was refused by its node;
    /// none once it has taken one, or before it ever failed.
    #[must_use]
    pub fn again_at(&self, machine: Place<'_>, gift: Gift, name: &str) -> Option<u64> {
        let waits = self.again.get(&keyed(machine)).map(|waiting| {
            let minute = waiting.failed_at.saturating_add(AGAIN_MS);
            if gift == Gift::Stop || !waiting.tried.contains(name) {
                return minute;
            }
            minute.max(waiting.backed_from.saturating_add(waiting.wait))
        });
        let alone = self
            .alone_at(machine, name)
            .map(|failed_at| failed_at.saturating_add(AGAIN_MS));
        waits.max(alone).max(self.slow_for(machine, gift, name))
    }

    /// When the press's road may ask `machine` again for `gift` of the
    /// stop kept under `name`, a stop on everything whose run there
    /// keeps failing (`every.rs`); none for any other gift.
    fn slow_for(&self, machine: Place<'_>, gift: Gift, name: &str) -> Option<u64> {
        let (_, until) = self.slow_until(machine, name)?;
        (gift == Gift::Stop).then_some(until)
    }

    /// How long after its last failure `machine` is tried again with
    /// `gift` of the stop kept under `name`, in milliseconds, as a journal
    /// line says it; none as [`Carrier::again_at`] gives none.
    #[must_use]
    pub fn again_in(&self, machine: Place<'_>, gift: Gift, name: &str) -> Option<u64> {
        let until = self.again_at(machine, gift, name)?;
        // A run the press's road saw fail is a failure of the machine's
        // too, noted no earlier than its longer wait began.
        let failed_at = self
            .again
            .get(&keyed(machine))
            .map(|waiting| waiting.failed_at)
            .max(self.alone_at(machine, name))?;
        Some(until.saturating_sub(failed_at))
    }

    /// When the stop kept under `name` last failed alone for `machine`,
    /// one that couldn't start here for it or that its node refused, in
    /// milliseconds; none where it never did.
    pub(super) fn alone_at(&self, machine: Place<'_>, name: &str) -> Option<u64> {
        self.alone.get(&(keyed(machine), name.to_owned())).copied()
    }

    /// Whether `machine` couldn't take what it was given and is still
    /// waiting out how long it waits for `gift` of `name`. Every gift
    /// waits at least the minute after its last failure, so a machine
    /// that failed in this look is given nothing more in it in the
    /// realm it failed in, but for a failure that was one stop's
    /// alone, which holds back that stop.
    pub(super) fn waits(&self, machine: Place<'_>, at: u64, gift: Gift, name: &str) -> bool {
        self.again_at(machine, gift, name)
            .is_some_and(|until| at < until)
    }

    /// Reads each failure stamped later than `at`, as after the clock was
    /// stepped back, as failing at `at`, so the step costs each wait at
    /// most its own length from now rather than the step, and a wait keeps
    /// how long it had grown.
    pub(super) fn read_as_now(&mut self, at: u64) {
        for waiting in self.again.values_mut() {
            waiting.failed_at = waiting.failed_at.min(at);
            waiting.backed_from = waiting.backed_from.min(at);
        }
        for failed_at in self.alone.values_mut() {
            *failed_at = (*failed_at).min(at);
        }
        self.slow_as_now(at);
    }

    /// Holds the stop kept under `name` back from `machine` alone for the
    /// minute after `at`, leaving every other stop free to reach it. A
    /// stop is tried only once its hold is let go, so none stands here to
    /// keep.
    pub(super) fn hold_alone(&mut self, machine: Place<'_>, name: &str, at: u64) {
        self.alone.insert((keyed(machine), name.to_owned()), at);
    }

    /// Notes whether `machine` took `gift` of the stop kept under `name`,
    /// the give it was in answering at `at`. One that didn't waits a
    /// minute for a stop. For a resume or an end the machine's resumes and
    /// ends wait a minute too, from `at`, or, where the run never ran
    /// there or the act never reached it, twice as long as they waited
    /// last when this one had failed before, and as long as they did
    /// when it hadn't, up to an hour; a stop its machine failed leaves
    /// the wait as it was, since a stop is tried each minute and would
    /// double it sixty times an hour. One that took anything is in
    /// reach, so it waits on nothing, the longer wait of a stop on
    /// everything whose run kept failing there (`every.rs`) among it:
    /// a run has landed. And one that couldn't start here,
    /// or that the machine's node refused, holds back only this stop
    /// from it, for the minute; a refusal, its node's own answer, shows
    /// the machine in reach besides, so whatever was refused, a stop as
    /// much as a resume or an end, it cuts a wait the machine's resumes
    /// and ends had grown back to the minute, counted as before from
    /// when one of them last failed, so one owed since longer goes at
    /// once. `at` is never earlier than the look began, and
    /// [`Carrier::read_as_now`] leaves no stamp from an earlier look later
    /// than that, while a machine that failed earlier in this look waits
    /// out the minute from then, so it isn't tried again before the next
    /// look reads its stamp as now: a failure never moves a stamp back.
    /// The later of the two is kept all the same, so that holds should a
    /// stamp ever come from elsewhere.
    pub(super) fn took(
        &mut self,
        machine: Place<'_>,
        at: u64,
        gift: Gift,
        name: &str,
        failed: Option<&Failed>,
    ) {
        let Some(failed) = failed else {
            let taken = keyed(machine);
            self.again.remove(&taken);
            self.slow.retain(|(slowed, _), _| *slowed != taken);
            return;
        };
        if failed.alone {
            self.hold_alone(machine, name, at);
            if failed.refused
                && let Some(waiting) = self.again.get_mut(&keyed(machine))
            {
                waiting.wait = AGAIN_MS;
            }
            return;
        }
        let waiting = self.held(machine, at);
        if gift == Gift::Stop {
            return;
        }
        waiting.wait = if !failed.never_ran || waiting.tried.is_empty() {
            AGAIN_MS
        } else if waiting.tried.contains(name) {
            waiting.wait.saturating_mul(2).min(AGAIN_MOST_MS)
        } else {
            waiting.wait
        };
        waiting.backed_from = waiting.backed_from.max(at);
        waiting.tried.insert(name.to_owned());
    }

    /// Holds `machine` the minute after `at`, as after any failure there,
    /// and answers how it waits.
    pub(super) fn held(&mut self, machine: Place<'_>, at: u64) -> &mut Waiting {
        let waiting = self.again.entry(keyed(machine)).or_insert_with(|| Waiting {
            failed_at: at,
            backed_from: at,
            wait: AGAIN_MS,
            tried: BTreeSet::new(),
        });
        waiting.failed_at = waiting.failed_at.max(at);
        waiting
    }
}
