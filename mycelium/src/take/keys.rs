//! The keys a node takes a build of mycelium by: how its unit gives
//! them, what one is as nix writes it, and the names they go by in a
//! sentence. A build of mycelium runs as the node, so whoever holds
//! any one of them decides what the node runs as.

/// The variable a unit gives a node a key it takes mycelium by in,
/// the first where it gives several, as `mycelium node --take-key`
/// does. A unit that gives a key starts whichever build its link
/// names, and a build from before takes refuses a flag it doesn't
/// know and ignores a variable. Set to nothing, it gives no key, and
/// neither does [`KEYS_ALSO`] then.
pub const KEY_GIVEN: &str = "MYCELIUM_TAKE_KEY";

/// The variable a unit gives a node the keys it takes mycelium by as
/// well in, each a word of it, as `mycelium node --take-key` given
/// again does. They go in a variable of their own since a build that
/// knows one key alone reads [`KEY_GIVEN`] whole as that key: given
/// two there it would take no build, and so never the one that reads
/// both. They are read only beside a first key: a unit keeps its
/// machine out of takes by setting [`KEY_GIVEN`] to nothing, and a
/// build from before this variable leaves it in the environment of
/// all it starts, where it must give a node a session started none.
pub const KEYS_ALSO: &str = "MYCELIUM_TAKE_KEY_ALSO";

/// `said` as a key a build of mycelium may be signed by, where it is
/// one as nix writes a key it trusts: a name, a colon and the
/// key itself in base64. Nix reads each word of what it is given as a
/// key and trusts them all, so a key holding a space would be several.
///
/// # Errors
///
/// When it is anything else.
pub fn key(said: &str) -> Result<String, String> {
    let of = |part: &str, marks: &str| {
        !part.is_empty()
            && part
                .chars()
                .all(|letter| letter.is_ascii_alphanumeric() || marks.contains(letter))
    };
    match said.split_once(':') {
        Some((label, encoded)) if of(label, "-._") && of(encoded, "+/=") => Ok(said.to_owned()),
        _ => Err(format!(
            "{said:?} is no key as nix writes one: a name, a colon and the key itself, and \
             nothing else"
        )),
    }
}

/// The names `keys` go by, each the part before its colon, as a
/// sentence says whichever of them signed: one alone, or each with
/// `or` between.
#[must_use]
pub fn signers(keys: &[String]) -> String {
    let names = keys
        .iter()
        .map(|key| key.split_once(':').map_or(key.as_str(), |(name, _)| name));
    names.collect::<Vec<_>>().join(" or ")
}
