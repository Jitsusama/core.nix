//! What `mycelium rename` takes, and how it asks the node which
//! machines and sessions there are before a hypha is renamed.

use std::fs;
use std::io;
use std::path::Path;

use mycelium::place;
use mycelium::share::renamed::asked::{Asked, Node, rename};

use super::{Client, Here, Request, Response, open, print_line, read_reply};

/// A hypha to rename.
#[derive(clap::Args)]
pub(super) struct Renaming {
    #[command(flatten)]
    here: Here,
    /// The hypha's id, such as `QEST-20261112-HARBOR`.
    quest: String,
}

/// Gives the hypha `renaming` names its id under `HYPH` on this
/// machine, where nothing refuses it, asking the node at `socket`
/// which machines and sessions there are, and prints a JSON line
/// saying what was renamed.
pub(super) fn renames(renaming: Renaming, realm: String, socket: &Path) -> io::Result<()> {
    let Renaming { here, quest: was } = renaming;
    let named = match fs::read_to_string(place::hyphae_named(&realm)) {
        Ok(named) => Some(named),
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(error),
    };
    let (_, membership, places) = open(here, realm)?;
    let asked = Asked {
        places: &places,
        machine: &membership.machine,
        was: &was,
        named: named.as_deref(),
    };
    let node = || heard(socket, &was).map_err(|error| error.to_string());
    let renamed = rename(&asked, node).map_err(io::Error::other)?;
    print_line(&serde_json::json!({
        "quest": renamed.quest,
        "was": renamed.was,
        "mentions": renamed.mentions,
        "files": renamed.files,
        "said": renamed.said,
    }))
}

/// What the node at `socket` says a rename of the hypha `was` is
/// judged by: its machines and its sessions, each asked once.
fn heard(socket: &Path, was: &str) -> io::Result<Node> {
    let mut client = Client::connect(socket)?;
    let mut ask = |request: &Request| -> io::Result<Response> {
        read_reply(client.ask(request)?)?.map_err(io::Error::other)
    };
    let unlike = |asked: &str| io::Error::other(format!("the node answered {asked} unlike them"));
    let Response::Machines(machines) = ask(&Request::Machines)? else {
        return Err(unlike("its machines"));
    };
    let Response::Sessions(sessions) = ask(&Request::Sessions)? else {
        return Err(unlike("its sessions"));
    };
    Ok(Node::heard(&machines, &sessions, was))
}
