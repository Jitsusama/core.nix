//! What `mycelium vita` takes and prints, the swarm's health as one
//! count, and what `mycelium unanswered` prints, the whole of the
//! count's row of questions.

use std::io::{self, Write as _};
use std::path::Path;

use super::{Output, SWARM_WITHIN, look, print_line, print_records};

/// What is asked of the swarm's health, by the words after `vita`.
#[derive(clap::Args)]
pub(super) struct VitaAsked {
    #[command(flatten)]
    output: Output,
}

/// Prints the count of `realm` as the node at `socket` holds it now, as
/// [`mycelium::vita`] reads it: drawn for a person, to the terminal's
/// width or whole into a pipe, or, asked for JSON, the count as one line.
pub(super) fn vita(socket: &Path, realm: &str, asked: &VitaAsked) -> io::Result<()> {
    let count = mycelium::vita::read(socket, realm, SWARM_WITHIN)?;
    if asked.output.json() {
        return print_line(&count);
    }
    let drawn = mycelium::vita::drawn(&count, &look());
    io::stdout().lock().write_all(drawn.as_bytes())
}

/// Draws what waits on the mesh for a person, to the terminal's width,
/// or whole into a pipe; or, asked for JSON, prints each record as the
/// node holds it.
pub(super) fn unanswered(socket: &Path, output: &Output) -> io::Result<()> {
    if output.json() {
        return print_records(socket, mycelium::unanswered::KIND);
    }
    let records = mycelium::swarm::records(socket, mycelium::unanswered::KIND, SWARM_WITHIN)?;
    let drawn = mycelium::unanswered::drawn(&records, &look());
    io::stdout().lock().write_all(drawn.as_bytes())
}
