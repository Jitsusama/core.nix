//! What a look points at, opened where Joel is: Return on a look in
//! the finder's list hands a page on the web to the desktop's opener
//! (opener.rs), on a thread of its own, and the list stays for the
//! next. Where the portal runs on no desktop, as through ssh, or the
//! look points at something that's no page, the line says what it
//! points at instead: an address whole, which his terminal opens
//! under the mouse and `y` copies.

use std::io::Write;

use super::super::Window;
use crate::looks::{self, Look};
use crate::opener::{Open, Opened};

impl<Out: Write> Window<Out> {
    /// Has the page a look points at opened, and says so; or says
    /// what it points at where nothing here opens it.
    pub(super) fn points(&mut self, look: &Look) {
        let open = self.opener.zip(looks::opens(look)).map(|(with, target)| {
            let target = target.to_owned();
            Open { with, target }
        });
        let Some(open) = open else {
            self.modes.note = Some(vec![looks::said(look)]);
            return;
        };
        let said = format!("opening {}", open.target);
        // A thread that has gone opens nothing: the address is said.
        let sent = self.browses.send(open).is_ok();
        let said = if sent { said } else { looks::said(look) };
        self.modes.note = Some(vec![said]);
    }

    /// Says an opener that failed, with the address it was handed,
    /// so he still has it; one that went well says nothing more.
    pub(in crate::window) fn opened(&mut self, opened: Opened) {
        if let Err(why) = opened.went {
            let failed = format!("couldn't open it: {why}");
            self.modes.note = Some(vec![failed, opened.target]);
        }
    }
}
