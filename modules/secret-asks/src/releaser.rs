//! What a daemon decides of its own, whichever releases through the
//! engine: what it may release, how a value is read and held, and what
//! command it runs in.

use std::path::PathBuf;
use std::process::Command;

use crate::ask::Ask;

/// A value read to be released, its bytes zeroed once it's let go.
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Secret {
        Secret(value)
    }

    /// The value, for the command it's released to alone.
    pub fn reveal(&self) -> &str {
        &self.0
    }
}

impl Drop for Secret {
    fn drop(&mut self) {
        // SAFETY: zeroes are valid UTF-8, so the string stays a string.
        unsafe { self.0.as_bytes_mut() }.fill(0);
    }
}

/// Why a value couldn't be read after a yes, said to the two who read
/// it and can do different things about it: the session in its ask's
/// answer, which can ask again or tell its orchestrator, and the person
/// on his row, who is told what came of his yes and never what is a
/// session's to do.
pub struct Unread {
    /// What the session's answer says.
    pub session: String,
    /// What the person's row says.
    pub person: String,
    /// The fault of the machine's own it went unread for, where it was
    /// one, in words fixed as the releaser was built: the journal says
    /// them at warning, and nothing else of why, so its type keeps a
    /// manager's words out. None is an everyday end, as a prompt left
    /// alone is, said at notice.
    pub fault: Option<&'static str>,
}

/// One saying for both, as a releaser with nothing more to tell the
/// one than the other gives.
impl From<String> for Unread {
    fn from(why: String) -> Unread {
        Unread {
            session: why.clone(),
            person: why,
            fault: None,
        }
    }
}

/// What a daemon decides of its own: what it may release, whether the
/// session is locked, how a value is read, and what command it runs in.
pub trait Releaser: Send + Sync {
    /// Why an ask may not be served at all, where it may not, in words
    /// for its session. Asked as an ask is first read, where it's then
    /// answered refused, unseen, and again at each yes, where a why
    /// ends the ask for good: answered failed where the ask is the
    /// one a line showed, and refused where it was written over with
    /// one no line showed. So one that would pass by itself costs the
    /// asker its ask, not one yes.
    fn refused(&self, ask: &Ask) -> Option<String>;
    /// Whether the session in front is locked, when no yes is taken.
    fn locked(&self) -> bool;
    /// The value an ask names, read once Joel has said yes.
    ///
    /// # Errors
    ///
    /// Where it can't be read, saying why to the session and to the
    /// person, neither of which reaches the journal, and the fault of
    /// the machine's own it was, where it was one, which does.
    fn read_value(&self, ask: &Ask) -> Result<Secret, Unread>;
    /// The command an ask runs, given the value; its standard input,
    /// output and error are the engine's to set.
    ///
    /// # Errors
    ///
    /// Where it can't be made, saying why to the session. The journal
    /// is told the why whole, at warning, so it's worded without the
    /// value and without a manager's own words.
    fn command(&self, ask: &Ask, value: &Secret) -> Result<Command, String>;
    /// The program an ask's command comes to, as this releaser resolves
    /// it, which a standing yes is to as much as the command's words;
    /// none by default, so a releaser that resolves none makes no grant.
    fn program(&self, ask: &Ask) -> Option<PathBuf> {
        let _ = ask;
        None
    }
    /// Whether it runs an ask from another machine kept from this
    /// machine's home, as such an ask must be run. Not by default, so a
    /// releaser that doesn't know such asks has each refused unseen
    /// rather than run in a tree it never named.
    fn keeps_apart(&self) -> bool {
        false
    }
    /// Whether it lets a value go to the machine an ask was asked on,
    /// sealed to the session that asked, for a command that runs there
    /// and not here. Not by default, so a releaser that doesn't know
    /// such asks has each refused unseen, and no value of its leaves
    /// this machine.
    fn seals(&self) -> bool {
        false
    }
    /// What to tell the agent of what the releaser did once a release was
    /// answered, its command run or not, a sentence each; nothing by
    /// default.
    fn after(&self, ask: &Ask) -> Vec<String> {
        let _ = ask;
        Vec::new()
    }
}
