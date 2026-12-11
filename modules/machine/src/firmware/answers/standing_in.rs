//! An fwupd a case answers for, as a round asks it: what it answers
//! each ask and the asks made of it. Apart from the round it stands
//! in for, which the rows' cases ask through it too, so what they read
//! is what the daemon makes.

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
