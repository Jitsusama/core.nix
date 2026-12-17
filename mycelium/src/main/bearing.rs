//! `mycelium bearing`: the realm's bearing, the person's standing
//! words to every session of the realm, laid at this machine's node
//! from a file, and read where the node shows it.
//!
//! A laying asks the node, which says who may lay one and where. A
//! showing asks nothing: it prints the file the node writes beside
//! the socket a session reaches it by, which is the file every
//! session of the realm reads, so what it prints is what they hold.

use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use mycelium::wire::{LayBearing, Request, Response, TEXT_MOST};

use super::Client;

/// What `mycelium bearing` is asked.
#[derive(clap::Args)]
pub(super) struct BearingAsked {
    #[command(subcommand)]
    pub(super) act: BearingAct,
}

/// What `mycelium bearing` is asked to do.
#[derive(clap::Subcommand)]
pub(super) enum BearingAct {
    /// Lays a file's text as the realm's bearing.
    ///
    /// The text is laid whole, in place of the bearing kept: nothing
    /// is added to it.
    /// It is laid at the machine no machine made, by the person's own
    /// login or a session begun outside every fence, and that
    /// machine's links bring it to each machine it makes. Every
    /// session of the realm then holds it in its prompt, so it is at
    /// most 16384 bytes.
    #[command(after_help = "Example:\n  mycelium bearing lay standing-words.md")]
    Lay {
        /// The file whose text is laid: UTF-8, of letters, line ends
        /// and tabs.
        file: PathBuf,
    },
    /// Prints the bearing this machine's sessions read.
    ///
    /// It prints the file this machine's node keeps beside its socket,
    /// and asks the node nothing. Where the node keeps none it prints
    /// nothing and says so.
    #[command(after_help = "Example:\n  mycelium bearing show")]
    Show,
}

/// Does what `asked` asks of the bearing of `realm`: lays one at the
/// node at `socket`, or prints the one shown beside the socket this
/// process reaches its node by, the `worker` socket where it was told
/// one and else `socket`.
///
/// # Errors
///
/// A file that can't be laid, saying why; the node's refusal, in its
/// words; and a shown bearing that can't be read.
pub(super) fn asked(
    socket: &Path,
    worker: Option<&Path>,
    realm: &str,
    asked: BearingAsked,
) -> io::Result<ExitCode> {
    match asked.act {
        BearingAct::Lay { file } => lay(socket, &file),
        BearingAct::Show => show(worker.unwrap_or(socket), realm),
    }
}

/// Lays `file`'s text as the bearing at the node at `socket`, and
/// prints the sum, the length and the instant the node keeps it by.
fn lay(socket: &Path, file: &Path) -> io::Result<ExitCode> {
    let unlaid = |why: String| io::Error::other(format!("{}: {why}", file.display()));
    let long = |bytes: u64| {
        unlaid(format!(
            "it is {bytes} bytes and a bearing holds {TEXT_MOST} at the most, since every \
             session's prompt holds it, so nothing is laid; lay a shorter one"
        ))
    };
    let length = fs::metadata(file)
        .map_err(|error| unlaid(format!("it can't be read ({error}), so nothing is laid")))?
        .len();
    if usize::try_from(length).is_ok_and(|length| length > TEXT_MOST) {
        return Err(long(length));
    }
    let bytes = fs::read(file)
        .map_err(|error| unlaid(format!("it can't be read ({error}), so nothing is laid")))?;
    let text = String::from_utf8(bytes).map_err(|_| {
        unlaid("it is not UTF-8 text, so nothing is laid; lay a file of text".to_owned())
    })?;
    let mut node = Client::connect(socket).map_err(|error| {
        let why = format!("this machine's node couldn't be asked, so nothing is laid: {error}");
        io::Error::new(error.kind(), why)
    })?;
    match node.ask(&Request::LayBearing(LayBearing { text }))? {
        Ok(Response::Bearing(kept)) => {
            let mut out = io::stdout().lock();
            writeln!(
                out,
                "laid: sha256 {}, {} bytes, at {}",
                kept.sha256,
                kept.text.len(),
                kept.at
            )?;
            Ok(ExitCode::SUCCESS)
        }
        Ok(_) => Err(io::Error::other(
            "the node answered a bearing laid as it answers another ask, so nothing is known \
             laid; what it shows says what is kept",
        )),
        Err(why) if why.starts_with(mycelium::stop_kept::UNREAD_BY_AN_OLDER_NODE) => {
            Err(io::Error::other(format!(
                "this machine's node runs a build from before it kept a bearing, so nothing \
                 is laid; lay it again once the node is updated ({why})"
            )))
        }
        Err(why) => Err(io::Error::other(why)),
    }
}

/// Prints the bearing of `realm` shown beside `socket`, whole and as
/// it is; where none is shown there, prints nothing and says so.
fn show(socket: &Path, realm: &str) -> io::Result<ExitCode> {
    let shown = socket.with_file_name(format!("{realm}.bearing"));
    match fs::read(&shown) {
        Ok(text) => {
            io::stdout().lock().write_all(&text)?;
            Ok(ExitCode::SUCCESS)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            tell!(
                "mycelium: this machine's node shows no bearing for {realm}: {} is not there",
                shown.display()
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(error) => Err(io::Error::new(
            error.kind(),
            format!("{} can't be read: {error}", shown.display()),
        )),
    }
}
