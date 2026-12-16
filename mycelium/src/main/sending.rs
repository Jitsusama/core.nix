//! What `mycelium send` takes: who says the line, a session by its
//! name or a program that is no session by its label, and what it
//! says to whom.

use mycelium::group::Group;
use mycelium::record::Intent;
use mycelium::wire::{Draft, Saying};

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
