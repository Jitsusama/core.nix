//! Who asked for a session's cell, kept on the line of its hold.
//!
//! A start may say who asked for its cell, a cell or the person
//! ([`crate::wire::Start::made_by`]), and the node's book keeps that
//! word on the start's line for as long as it holds the line; a
//! session's record names its maker by the newest line of its hold.
//! A session the node begins again runs in a new hold, by a start of
//! the node's own, and that start named nobody: the session's record
//! named no maker from then on, and the map, which draws a cell to
//! the cell that asked for it by that word alone, lost its line at
//! every boot and every regrow.
//!
//! So the line kept of a hold keeps the word the book says of that
//! hold, and where the book says none what the line before said of
//! the same session ([`kept`]); and the start that begins the session
//! again says it ([`Line::maker`]), which the book then keeps of the
//! hold it runs in again. It is the asker's word as a start said it
//! and never one of this node's: nothing here reads a presence, and
//! a line another account could have written names nobody. Nothing
//! weighs the word, as nothing weighs a start's.

use super::Line;
use crate::node::starts::Naming;
use crate::wire::Maker;

/// Who asked for the cell of the session in a hold, as the line kept
/// of that hold says it: who `named`, what this node's book names of
/// the hold, says, and where the book names nobody who `before`, the
/// line kept of it before of the same session, said. The book is
/// read by the hold as a session's record reads it, so the line and
/// the record say one word while the book holds its line, and the
/// line keeps the word once the book has let that line go.
pub(in crate::node) fn kept(named: Option<&Naming>, before: Option<&Line>) -> Option<Maker> {
    let booked = named.and_then(|naming| naming.made_by.clone());
    booked.or_else(|| before.and_then(|line| line.made_by.clone()))
}

impl Line {
    /// Who the start that begins this line's session again says
    /// asked for its cell: the maker the line keeps, and only where
    /// `own`, that no other account could have written the line
    /// ([`super::Kept::own`]), as its starter is believed. A line
    /// that could be another's would otherwise draw its session
    /// under any cell that account chose.
    pub(in crate::node) fn maker(&self, own: bool) -> Option<Maker> {
        self.made_by.clone().filter(|_| own)
    }
}
