//! The cases of a pass ahead's hands, and the road they are run over:
//! one that answers as it was told to and keeps each ask in its
//! order, so a case reads which steps were taken and never waits on
//! a node, a harness or a clock.

use std::collections::VecDeque;

use super::{Asked, Laid, Named, Packed, Road, Unpacked};
use crate::wire::BulkPart;

mod bound;
mod refused;
mod said;
mod steps;
mod whole_next;

/// The machine the cases' session runs on.
const HERE: &str = "skiff";

/// The session whose scratch the cases send ahead, to tern.
fn asked() -> Asked {
    Asked {
        quest: "QEST-20261216-AAAAAA".to_owned(),
        session: "0193-ab".to_owned(),
        to: "tern".to_owned(),
    }
}

/// Part `number` of pass `pass`, of 300 bytes, as the ahead file
/// names it.
fn named(pass: u64, number: u8) -> Named {
    Named {
        file: format!("0193-ab.ahead.{pass}.{number}.tar"),
        bytes: 300,
        sha256: format!("sum-{pass}-{number}"),
    }
}

/// That part as a look finds it: `sent` of its bytes sent, and
/// landed with the sum the ahead file names where `landed`.
fn fared(pass: u64, number: u8, sent: u64, landed: bool) -> BulkPart {
    let named = named(pass, number);
    BulkPart {
        file: named.file,
        bytes: named.bytes,
        sent,
        landed: landed.then_some(named.sha256),
        refused: None,
    }
}

/// A pass of `parts` parts, none of it bare.
fn packed(pass: u64, parts: u64) -> Result<Packed, Unpacked> {
    Ok(Packed::Pass {
        pass,
        parts,
        bare: false,
    })
}

/// The landing's answer that pass `pass` stands laid there.
fn laid(pass: u64) -> Result<Laid, String> {
    Ok(Laid {
        pass: Some(pass),
        ..Laid::default()
    })
}

/// A road that answers as it was told to, and each ask put to it.
struct Told {
    /// What the harness answers each pass asked, in their order.
    packs: VecDeque<Result<Packed, Unpacked>>,
    /// What the node answers a bind.
    binds: Result<(), String>,
    /// How many looks find the landing without the ahead file
    /// before one finds it held.
    unheld: usize,
    /// What the ahead file names, at whichever pass is asked.
    names: Result<Vec<Named>, String>,
    /// What the node answers each send, in their order.
    sends: VecDeque<Result<Vec<BulkPart>, String>>,
    /// What each look after a send finds, in their order.
    looks: VecDeque<Result<Vec<BulkPart>, String>>,
    /// What the landing answers each lay, in their order.
    lays: VecDeque<Result<Laid, String>>,
    /// What the harness answers a pass kept as landed.
    keeps: Result<(), String>,
    /// How many waits it grants before it gives a pass up.
    waits: usize,
    /// Each ask, in the order it was put.
    did: Vec<String>,
}

impl Told {
    /// A road whose harness answers `packs` and whose every other
    /// ask goes well: the landing holds the ahead file at the first
    /// look and waits are granted without end.
    fn packing(packs: impl IntoIterator<Item = Result<Packed, Unpacked>>) -> Self {
        Self {
            packs: packs.into_iter().collect(),
            binds: Ok(()),
            unheld: 0,
            names: Ok(Vec::new()),
            sends: VecDeque::new(),
            looks: VecDeque::new(),
            lays: VecDeque::new(),
            keeps: Ok(()),
            waits: usize::MAX,
            did: Vec::new(),
        }
    }

    /// The asks put to it, as one line a case compares.
    fn did(&self) -> String {
        self.did.join(", ")
    }
}

impl Road for Told {
    fn here(&self) -> &str {
        HERE
    }

    fn pack(&mut self, _: &Asked, whole: bool) -> Result<Packed, Unpacked> {
        self.did
            .push(if whole { "pack whole" } else { "pack" }.to_owned());
        self.packs.pop_front().expect("a pass asked past the last")
    }

    fn bind(&mut self, _: &Asked) -> Result<(), String> {
        self.did.push("bind".to_owned());
        self.binds.clone()
    }

    fn held(&mut self, _: &Asked) -> Result<bool, String> {
        self.did.push("held".to_owned());
        let held = self.unheld == 0;
        self.unheld = self.unheld.saturating_sub(1);
        Ok(held)
    }

    fn named(&mut self, _: &Asked, pass: u64) -> Result<Vec<Named>, String> {
        self.did.push(format!("named {pass}"));
        self.names.clone()
    }

    fn send(&mut self, _: &Asked, pass: u64) -> Result<Vec<BulkPart>, String> {
        self.did.push(format!("send {pass}"));
        self.sends.pop_front().expect("a send asked past the last")
    }

    fn fared(&mut self, _: &Asked, pass: u64) -> Result<Vec<BulkPart>, String> {
        self.did.push(format!("fared {pass}"));
        self.looks.pop_front().expect("a look past the last")
    }

    fn wait(&mut self, moved: bool) -> bool {
        self.did
            .push(if moved { "wait moved" } else { "wait still" }.to_owned());
        let granted = self.waits > 0;
        self.waits = self.waits.saturating_sub(1);
        granted
    }

    fn lay(&mut self, _: &Asked) -> Result<Laid, String> {
        self.did.push("lay".to_owned());
        self.lays.pop_front().expect("a lay asked past the last")
    }

    fn keep(&mut self, _: &Asked, pass: u64) -> Result<(), String> {
        self.did.push(format!("keep {pass}"));
        self.keeps.clone()
    }
}
