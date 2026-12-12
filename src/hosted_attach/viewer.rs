//! What a viewer that wraps `mycelium attach` says of itself. Such a
//! viewer runs the attach on a terminal of its own and draws some of the
//! session itself, as its status line, and the attach is all the host
//! hears of it. So it names its features in a variable, and the attach
//! says them to the host after the ones it judges of its own terminal.
//! The names are the host's to understand: here they are held to a shape
//! and passed on, and a name grants nothing, saying only what its viewer
//! draws or does. A session held here is joined through its holder, which
//! takes no features, so that join never reads the variable.

use std::ffi::OsStr;
use std::io;

use super::{DIRECT, FEATURES};

/// The variable a viewer that wraps an attach names its features in, a
/// comma between one name and the next. Unset, or set to nothing, it
/// says none.
pub const VARIABLE: &str = "MYCELIUM_VIEWER_FEATURES";

/// The most names a viewer says.
pub const NAMES_MOST: usize = 8;

/// The most bytes one name has.
pub const NAME_LONGEST: usize = 32;

/// What an attach ends on where its viewer's list breaks its shape,
/// whichever way it does: the whole shape, and the variable it is read
/// from, so whoever wrote the viewer mends the list in one reading.
pub const REFUSED: &str = "MYCELIUM_VIEWER_FEATURES is no list of a viewer's features: it takes \
                           8 names at most with a comma between, each 1 to 32 ASCII lowercase \
                           letters, digits and dashes, and none of edit, suspend and direct, \
                           which attach says for itself";

/// The features a viewer named in `said`, what [`VARIABLE`] holds: its
/// names as given, in the order given, or none where it is unset or
/// empty.
///
/// # Errors
///
/// When the list breaks its shape ([`REFUSED`]): it is refused whole, so
/// no name of a list its viewer got wrong is ever said to a host.
pub fn named(said: Option<&OsStr>) -> io::Result<Vec<String>> {
    let Some(said) = said.filter(|said| !said.is_empty()) else {
        return Ok(Vec::new());
    };
    let refused = || io::Error::new(io::ErrorKind::InvalidInput, REFUSED);
    let list = said.to_str().ok_or_else(refused)?;
    // One name past the most is enough to see a list is too long, so
    // no more of a long one is kept than that.
    let names: Vec<&str> = list.split(',').take(NAMES_MOST + 1).collect();
    if names.len() > NAMES_MOST || !names.iter().all(|name| shaped(name)) {
        return Err(refused());
    }
    Ok(names.into_iter().map(str::to_owned).collect())
}

/// Whether `name` is one a viewer may say: 1 to [`NAME_LONGEST`] ASCII
/// lowercase letters, digits and dashes, and none of [`FEATURES`]. Those
/// three attach judges of the terminal it was given, which a viewer
/// can't know better: a list may add to them and never decide them.
fn shaped(name: &str) -> bool {
    (1..=NAME_LONGEST).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
        && !FEATURES.contains(&name)
}

/// What an attach from a terminal that can do `own` says it can do, as
/// the two lists a join asks by: the first as it asks the host, with
/// [`DIRECT`] only where `direct` allows it, and the second as it asks
/// to be passed on, by the host or by a child the host named, which
/// never says [`DIRECT`]. Each ends with the names this process's
/// viewer said of itself ([`VARIABLE`]).
///
/// # Errors
///
/// When what the viewer said breaks its shape, as [`named`] refuses it,
/// before anything is asked of a host.
pub(super) fn features(own: &[&str], direct: bool) -> io::Result<(Vec<String>, Vec<String>)> {
    let said = named(std::env::var_os(VARIABLE).as_deref())?;
    Ok((saying(own, direct, &said), saying(own, false, &said)))
}

/// `own` and then `said`, each in its order, without [`DIRECT`] unless
/// `direct`.
fn saying(own: &[&str], direct: bool, said: &[String]) -> Vec<String> {
    own.iter()
        .filter(|feature| direct || **feature != DIRECT)
        .map(|feature| (*feature).to_owned())
        .chain(said.iter().cloned())
        .collect()
}
