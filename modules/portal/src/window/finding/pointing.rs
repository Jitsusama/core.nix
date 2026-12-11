//! What a look points at, opened where Joel is: Return on a look in
//! the finder's list hands a page on the web to the desktop's opener
//! (opener.rs), on a thread of its own, and the list stays for the
//! next; a file on this machine that is words or a picture is
//! handed over the same (looks/here.rs), and a file on another
//! machine is copied out of its quest's folder here and the copy
//! handed over (looks/whole.rs). Where the portal runs on
//! no desktop, as through ssh, or the look points at something
//! nothing here opens, the line says what it points at instead: an
//! address whole, which his terminal opens under the mouse and `y`
//! copies. A look at something on its session's own machine that
//! nothing here is handed (its screen, a diff, a file no copy is
//! named for) leads to that session's cell, as his launcher's Open
//! does: Return shows it, where what it points at is read.
//!
//! A look that asks only to be seen is answered so once its page
//! has opened, as his launcher answers one it opens
//! (looks/answer.rs): its session stops needing him and the look
//! leaves the list, whether a want stands behind it or only its
//! session's presence says it. One nothing here opened is
//! answered nothing.

use std::io::Write;

use super::super::Window;
use crate::cells::{self, Cell};
use crate::looks::answer::{Lowered, Pointed, Tell};
use crate::looks::{self, Kind, Look};
use crate::opener::Open;

impl<Out: Write> Window<Out> {
    /// The cell of the session that points at a look on its own
    /// machine, where nothing of the look is handed to an opener
    /// here and the node holds that cell: the one Return on such a
    /// look shows. Its session is told nothing by that, so the look
    /// stays listed until its session lowers it.
    pub(super) fn led_by(&self, look: &Look) -> Option<Cell> {
        let copied = self.opener.is_some() && look.whole.is_some();
        let leads = look.kind == Kind::There && !copied;
        let address = look.address.as_deref().filter(|_| leads)?;
        cells::at(&self.held, address)
    }

    /// Has the page or the file here a look points at opened, and
    /// says so; or says what it points at where nothing here opens
    /// it.
    pub(super) fn points(&mut self, look: &Look) {
        // What is the same on every machine or lies on this one is
        // handed over as it is; a file on another is copied out of
        // its quest's folder here first, where its look names one.
        let as_it_is = looks::opens(look).map(|target| (target.to_owned(), None));
        let copied = || Some((look.target.clone(), Some(look.whole.clone()?)));
        let open = self.opener.zip(as_it_is.or_else(copied));
        let open = open.map(|(with, (target, whole))| Open {
            with,
            target,
            whole,
        });
        let Some(open) = open else {
            self.modes.note = Some(vec![looks::said(look)]);
            return;
        };
        let said = format!("opening {}", looks::called(look, open.whole.as_ref()));
        // A thread that has gone opens nothing: the address is said.
        let target = open.target.clone();
        let sent = self.browses.send(open).is_ok();
        let said = if sent { said } else { looks::said(look) };
        self.modes.note = Some(vec![said]);
        // What tells its session he saw it waits on the opener: each
        // page handed over waits its own turn, answer or none, since
        // the opener ends them in the order they were handed.
        if sent {
            let by = look.by.clone();
            let tell = look.answer.clone().map(|answer| Tell { answer, by });
            self.lowering.push((target, tell));
        }
    }

    /// Says an opener that failed, with the address it was handed,
    /// so he still has it; one that went well says nothing more,
    /// and has each session whose look it opened told he saw it.
    /// How telling one went is said by the cell's name, and once one
    /// is told the list is asked for again.
    pub(in crate::window) fn opened(&mut self, pointed: Pointed) {
        let opened = match pointed {
            Pointed::Page(opened) => opened,
            Pointed::Seen(Lowered { by, went }) => {
                // A look its session was told of is no longer the
                // node's to list: the list is asked for again, so
                // the row leaves with no key of his.
                if went.is_ok() {
                    self.read_lines();
                }
                let said = match went {
                    Ok(()) => format!("{by} is told you saw it"),
                    Err(why) => format!("couldn't tell {by} you saw it: {why}"),
                };
                self.modes.note = Some(vec![said]);
                return;
            }
        };
        // The first handed over of that address is the one that ended.
        let ended = self
            .lowering
            .iter()
            .position(|(target, _)| *target == opened.target);
        let seen = ended.and_then(|at| self.lowering.remove(at).1);
        match opened.went {
            // A thread that has gone tells nobody: the look stays.
            Ok(()) => {
                if let Some(tell) = seen {
                    let _ = self.lowers.send(tell);
                }
            }
            Err(why) => {
                let failed = format!("couldn't open it: {why}");
                self.modes.note = Some(vec![failed, opened.target]);
            }
        }
    }
}
