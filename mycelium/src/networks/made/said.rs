//! A network as its line of JSON says it: its kind, which every
//! network's is, each field by its name, its lead by the name of the
//! cell, and what it has none of left out.

use serde::ser::{Serialize, SerializeMap, Serializer};

use crate::networks::Network;

/// The fields of a network's line that change while it lives: all
/// but its name, its shape and its short name.
pub const LIVE: [&str; 11] = [
    "title", "title_by", "lead", "lead_by", "glyph", "within", "cells", "machines", "builders",
    "bridges", "counts",
];

impl Network {
    /// The cell that stands for it, by name: none where it holds no
    /// session.
    #[must_use]
    pub fn lead(&self) -> Option<&str> {
        let at = usize::try_from(self.lead).ok()?;
        let lead = self.lead_by.and(self.cells.get(at))?;
        Some(lead.as_str())
    }
}

impl Serialize for Network {
    /// Written by hand, since its lead is kept as a place among its
    /// cells and said as that cell's name, which no field alone holds,
    /// and its kind, always `network` for a reader of mixed lines, is
    /// said here and held by none: a word held by each of thousands
    /// of networks is what titling them all would else cost past the
    /// memory ten thousand cells' records are held within.
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut line = serializer.serialize_map(None)?;
        line.serialize_entry("kind", "network")?;
        line.serialize_entry("name", &self.name)?;
        line.serialize_entry("shape", &self.shape)?;
        line.serialize_entry("short", &self.short)?;
        line.serialize_entry("title", &self.title)?;
        line.serialize_entry("title_by", &self.title_by)?;
        if let Some(lead) = self.lead() {
            line.serialize_entry("lead", lead)?;
            line.serialize_entry("lead_by", &self.lead_by)?;
        }
        line.serialize_entry("glyph", &self.glyph)?;
        line.serialize_entry("within", &self.within)?;
        line.serialize_entry("cells", &self.cells)?;
        line.serialize_entry("machines", &self.machines)?;
        if !self.builders.is_empty() {
            line.serialize_entry("builders", &self.builders)?;
        }
        if !self.bridges.is_empty() {
            line.serialize_entry("bridges", &self.bridges)?;
        }
        line.serialize_entry("counts", &self.counts)?;
        line.end()
    }
}
