//! What the node says became of a buffer's session, and of bringing
//! it back.
//!
//! A buffer the node holds no cell for says why as far as the node
//! says: that its session ended, or that its machine isn't reached
//! (`became`). After a boot that isn't enough. The boot ends every
//! session of the machine, and its node begins them again one at a
//! time over minutes, so for that while a session it is about to
//! begin read as one that ended by itself, and he couldn't tell the
//! two apart (Joel, 2026-12-10: "I don't know if it just actually
//! ended or not"). The node now says on a session's row whether it
//! brings it back (`returns`), and the buffer says that: it's
//! coming, and why it waits; or it isn't brought back, and why.
//!
//! One that's coming is waited for as long as the node says so, not
//! the five minutes a node just back is given, and opens once it's
//! held as any buffer waited for does. Only a session's own machine
//! says this of it: a session of another machine says nothing of a
//! return here, and reads as it did.

use std::io::Write;

use serde_json::Value;

use crate::buffers::{Became, Returns};
use crate::cells;
use crate::record::Log;
use crate::window::Window;

/// What the node says became of a session, from its record cut to
/// how it stands (`node::states`), with the machine it runs on: its
/// id, then that it ended, as of when its record last changed, or
/// that its machine isn't reached, since when the node says, or
/// neither where it lives yet. None for a record that is no
/// session's, or one that says an end or a machine out of reach at
/// no time that can be read, which is as a session not listed.
pub(super) fn became(record: &Value) -> Option<(String, (Option<Became>, String))> {
    let text = |field: &str| record.get(field).and_then(Value::as_str);
    let id = text("key")?.strip_prefix("session:")?;
    let changed = || cells::seconds(text("at")?);
    let became = match text("state") {
        Some("ended") => Some(Became::Ended(changed()?)),
        Some("unreachable") => {
            // The node says since when in thousandths of a second.
            let since = record.pointer("/presence/unreachableSince");
            let since = since.and_then(Value::as_i64).map(|since| since / 1000);
            Some(Became::Unreached(since.or_else(changed)?))
        }
        _ => None,
    };
    let machine = text("machine").unwrap_or_default().to_owned();
    Some((id.to_owned(), (became, machine)))
}

/// What the node says of bringing back the session a record is of:
/// its id, then whether it waits, was begun, was refused or is let
/// go, with the node's why on one line, or the portal's own words
/// where one that waits or was begun has none. None for a record
/// that is no session's, one that says nothing of a return, and
/// one that says it in a shape this portal doesn't know, which a
/// later node may: each is as nothing said.
pub(super) fn returns(record: &Value) -> Option<(String, Returns)> {
    let id = record.get("key")?.as_str()?.strip_prefix("session:")?;
    let says = record.get("returning")?;
    // The node escapes what would steer a terminal; a node that
    // didn't still moves nothing here.
    let plain = |letter: char| if letter.is_control() { ' ' } else { letter };
    let why = says.get("why").and_then(Value::as_str).unwrap_or_default();
    let why: String = why.chars().map(plain).collect();
    let why = why.trim();
    let or = |ours: &str| if why.is_empty() { ours } else { why }.to_owned();
    let returns = match says.get("state")?.as_str()? {
        "waits" => Returns::Waits(or("it waits to be started again")),
        "asked" => Returns::Begun(or("it is being started again")),
        "failed" => Returns::Refused(why.to_owned()),
        "let-go" => Returns::LetGo(why.to_owned()),
        _ => return None,
    };
    Some((id.to_owned(), returns))
}

/// `what`, and why after it where the node said why.
fn with(what: &str, why: &str) -> String {
    if why.is_empty() {
        what.to_owned()
    } else {
        format!("{what}: {why}")
    }
}

impl<Out: Write> Window<Out> {
    /// What a node that answers last said of bringing back the
    /// session of the buffer at `address`. A silent node's last
    /// word is no word on what it does now.
    fn brings_back(&self, address: &str) -> Option<&Returns> {
        self.buffers.returns(address).filter(|_| self.answering)
    }

    /// Whether the node says the session of the buffer at `address`
    /// is to come: it's waited for past the five minutes a node
    /// just back is given.
    pub(super) fn comes_back(&self, address: &str) -> bool {
        self.brings_back(address).is_some_and(Returns::coming)
    }

    /// What the row of the buffer at `address` says of its session
    /// being brought back, in the few words a row ends in; none
    /// where the node says nothing of it.
    pub(super) fn returning_row(&self, address: &str) -> Option<String> {
        let says = match self.brings_back(address)? {
            // One that waits may wait on a hand of his: where its
            // node begins none after a boot, the why says so.
            Returns::Waits(_) => "waits to start",
            Returns::Begun(_) => "starting again",
            Returns::Refused(_) => "not brought back",
            Returns::LetGo(_) => "let go",
        };
        Some(says.to_owned())
    }

    /// What the line says as he asks for the buffer at `address`
    /// while the node says whether it brings its session back, with
    /// the node's why. One that's coming is remembered as wanted, so
    /// the window opens it once the node holds it; one that isn't
    /// says so, rather than have him wait on what won't come.
    pub(super) fn brought_back(&mut self, address: &str) -> Option<[String; 2]> {
        let returns = self.brings_back(address)?.clone();
        let called = self.called(address);
        let none = format!("no cell: {called}");
        Some(match returns {
            Returns::Waits(why) | Returns::Begun(why) => {
                let from = self.cell.address.clone();
                self.buffers.wants(address, &from);
                [format!("{called} isn't up yet"), why]
            }
            Returns::Refused(why) => [none, with("not brought back", &why)],
            Returns::LetGo(why) => [none, with("let go", &why)],
        })
    }

    /// How he reads what was said in the session of the buffer at
    /// `address`, which outlives its cell: the command that shows
    /// its record, by the buffer's number. None where the buffer
    /// kept no session, and where that session's log isn't on this
    /// machine: no node says a record kept on another yet
    /// (`record::far`), so the command would only say it can't,
    /// and most of his sessions run on machines that aren't this
    /// one. The logs' names are read as he asks, none of them
    /// opened.
    pub(super) fn read_by(&self, address: &str) -> Option<String> {
        let was = self.buffers.was(address)?;
        let number = self.buffers.number(address)?;
        let here = !was.session.is_empty() && Log::here(self.logs.as_deref()?, &was.session);
        here.then(|| format!(":Record {number} reads it"))
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn a_session_s_return_is_read_from_its_row_and_an_unknown_shape_is_nothing_said() {
        let row = |returning: Value| json!({"key": "session:s1", "returning": returning});
        let said = |returning: Value| returns(&row(returning)).map(|(_, returns)| returns);
        let id = returns(&row(json!({"state": "asked"}))).map(|(id, _)| id);
        assert_eq!(id.as_deref(), Some("s1"), "by its session's id");
        // The node's why is said as it comes, on one line.
        let why = json!({"state": "waits", "was": "h1", "why": " short of\nmemory "});
        let coming = Returns::Waits("short of memory".to_owned());
        assert_eq!(said(why), Some(coming));
        // One to come that says no why says which of the two it is.
        let waits = Returns::Waits("it waits to be started again".to_owned());
        assert_eq!(said(json!({"state": "waits"})), Some(waits));
        let asked = Returns::Begun("it is being started again".to_owned());
        assert_eq!(said(json!({"state": "asked", "hold": "h9"})), Some(asked));
        let failed = json!({"state": "failed", "why": "refused"});
        assert_eq!(said(failed), Some(Returns::Refused("refused".to_owned())));
        let let_go = said(json!({"state": "let-go"}));
        assert_eq!(let_go, Some(Returns::LetGo(String::new())));
        assert_eq!(with("let go", ""), "let go");
        assert_eq!(with("let go", "it runs already"), "let go: it runs already");
        // What a later node may say, and what is no word of a
        // return, is as nothing said.
        for unknown in [
            json!({"state": "carried"}),
            json!({"why": "no state"}),
            json!("waits"),
            Value::Null,
        ] {
            assert_eq!(said(unknown.clone()), None, "{unknown}");
        }
        let none = json!({"key": "session:s1", "state": "ended"});
        assert_eq!(returns(&none), None, "a row that says none");
        let cell = json!({"key": "cell:GATE01", "returning": {"state": "waits"}});
        assert_eq!(returns(&cell), None, "no session's row");
    }
}
