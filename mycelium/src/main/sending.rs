//! What `mycelium send` takes: who says the line, a session by its
//! name or a program that is no session by its label, and what it
//! says to whom; and which socket it is asked of.

use std::io;
use std::path::Path;

use mycelium::group::Group;
use mycelium::record::Intent;
use mycelium::wire::{Draft, NO_SUCH_ASK, Saying};

use super::intent;

/// The line to type, as the command's help shows it: by either
/// sayer, set to fit the narrowest terminal help is drawn in.
pub(super) const USAGE: &str = "mycelium send [OPTIONS] --text <TEXT>\n       \
                                <--from <FROM>|--program <LABEL>> <GROUPS>...";

/// What the command's help shows typed.
pub(super) const EXAMPLE: &str = "Example:\n  echo merged | mycelium send --from HARBOR --text - \
                                  peer.kelp01";

/// What `mycelium send` sends, as its flags say it.
#[derive(clap::Args)]
pub(super) struct Sending {
    /// Who sends it: a session, by its name.
    #[arg(long, required_unless_present = "program")]
    from: Option<String>,
    /// The program that sends it, where no session does, by a
    /// label of its own: 1 to 32 of a-z, 0-9 and `-`. This
    /// machine's node says the line under its own name with the
    /// label beside it, for a process of the node's account that
    /// runs in no hold; an answer by address to it reaches nobody.
    #[arg(long, value_name = "LABEL", value_parser = label)]
    #[arg(conflicts_with_all = ["from", "to_realm"])]
    program: Option<String>,
    /// What it asks of those who hear it: hold, question, finding, fyi
    /// or pivot.
    #[arg(long, value_parser = intent)]
    intent: Option<Intent>,
    /// The groups it goes to, such as `peer.4uhc5q`, or as the mesh
    /// writes them: `@4UHC5Q`, `#quest/4uhc5q`.
    #[arg(required = true, value_parser = Group::said)]
    pub(super) groups: Vec<Group>,
    /// What is said, or `-` to read it from standard input, so it
    /// never sits in a command line every process here can read.
    #[arg(long)]
    text: String,
    /// The realm it is for, by a flow, if not this one.
    #[arg(long = "to-realm")]
    to_realm: Option<String>,
    /// The id of the message it answers.
    #[arg(long)]
    re: Option<String>,
    /// That it only proposes an answer to what --re names, for the
    /// person behind those asked to confirm, so the ask stays open.
    /// It stays in its realm, since a crossing strips it.
    #[arg(long, requires = "re", conflicts_with = "to_realm")]
    proposes: bool,
}

/// `said` as a program's label, or why it is none.
fn label(said: &str) -> Result<String, String> {
    Saying::label(said).map(str::to_owned)
}

impl Sending {
    /// Whether it is a session's line and nothing a worker socket
    /// doesn't take of one: said under a name, for this realm, and
    /// as no proposal, which that socket's judge would keep as a
    /// plain answer.
    pub(super) const fn is_a_sessions_own(&self) -> bool {
        self.from.is_some() && self.program.is_none() && self.to_realm.is_none() && !self.proposes
    }

    /// Sends it: through the worker socket at `worker`, where the
    /// process was told one for the realm it asks of and the line
    /// is one that socket takes ([`Self::is_a_sessions_own`]), and
    /// else through the node at `socket`.
    pub(super) fn sent(self, socket: &Path, worker: Option<&Path>) -> io::Result<()> {
        let own = self.is_a_sessions_own();
        let (said, text) = self.said();
        match worker.filter(|_| own) {
            Some(worker) => said_from_its_hold(worker, said.draft, text),
            None => super::send(socket, said, text),
        }
    }

    /// What the node is asked to send, and the text it says, still
    /// to be read where it is `-`: a program's line names no
    /// sender, since its node says it under its own name.
    pub(super) fn said(self) -> (Saying, String) {
        let draft = Draft {
            from: self.from.unwrap_or_default(),
            groups: self.groups,
            intent: self.intent,
            text: String::new(),
            re: self.re,
            realm: self.to_realm,
            proposes: self.proposes,
        };
        let program = self.program;
        (Saying { draft, program }, self.text)
    }
}

/// Says `draft`, its words `text` or standard input where that is
/// `-`, through the worker socket at `worker`, as the session
/// present in the hold this process runs in: written as the mesh
/// writes a message, which that socket's node judges as it judges
/// the session's own, and printed as the node answered it. The hold
/// is the kernel's word and the name the draft's, so the node
/// refuses a name its hold's session doesn't answer to.
///
/// # Errors
///
/// Where nothing is said, nothing answers at `worker`, or its node
/// refuses the line, in the node's words; one started before it
/// took such a line is said as that, with who to tell.
fn said_from_its_hold(worker: &Path, mut draft: Draft, text: String) -> io::Result<()> {
    draft.text = super::said_text(text, io::stdin().lock())?;
    let (_, message) = mycelium::mesh::written(&draft, std::process::id());
    let ask = serde_json::json!({"SendOwn": {"message": message}});
    super::asked_of_worker(worker, &ask).map_err(|error| {
        let why = error.to_string();
        if error.kind() != io::ErrorKind::Other {
            let nowhere = format!("no node answers at {}: {why}", worker.display());
            io::Error::new(error.kind(), nowhere)
        } else if why.starts_with(NO_SUCH_ASK) {
            let took = "took a line said from a hold";
            io::Error::other(mycelium::from_before::told(took, Some(&why)))
        } else {
            error
        }
    })
}
