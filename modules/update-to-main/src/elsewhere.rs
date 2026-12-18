//! Whether a system built elsewhere may be switched to without building
//! it here: it's in the store, one this machine's kind can switch to, not
//! content-addressed, and Nix verifies a signature on it by a public key
//! `trusted_builders` names. The signature stands for its key holder's
//! word that the system is what this machine's main builds, so a key goes
//! in the list only when it signs nothing else: never a builder daemon's
//! key, which signs every path it builds for anyone who asks. A signature
//! doesn't age, so the system must say in its own files which machine it
//! is for, which commit of main it was built from and which commits of
//! the inputs the machine follows it was built with (`says`).

use crate::config::{Config, Kind};
use crate::follows::Followed;
use crate::git;
use crate::held;
use crate::run::{self, Failure};
use crate::system;
use crate::update::{HELD_FOR, SYSTEM, THEN_DOES};
use std::path::Path;

/// What comes before Nix's own line in a why that quotes one, so what
/// the follower tells on a desktop stops there (`crate::tell`): Nix words
/// its lines for whoever ran it, and may name what to type.
pub const NIX_SAID: &str = "; Nix said: ";

/// Why `system` mustn't be switched to as built elsewhere, if it mustn't.
pub fn built_by_a_trusted_builder(config: &Config, system: &Path) -> Result<(), Failure> {
    if config.trusted_builders.is_empty() {
        return Err(Failure::new(format!(
            "this machine names no trusted builder, so a system built elsewhere isn't \
             switched to{}without a {SYSTEM}, or once the module's trustedBuilders names \
             their public keys",
            THEN_DOES[1]
        )));
    }
    if let Some(key) = config
        .trusted_builders
        .iter()
        .find(|key| !is_public_key(key))
    {
        return Err(Failure::new(format!(
            "{key} isn't a public key, named as name:base64, so no signature is checked against it"
        )));
    }
    if !system.exists() {
        return Err(Failure::new(format!(
            "{} isn't in this machine's store yet{}again once it's copied here",
            system.display(),
            THEN_DOES[1]
        )));
    }
    let needs: &[&str] = match config.kind {
        Kind::Nixos => &["bin/switch-to-configuration", "nixos-version"],
        Kind::Darwin => &["activate", "darwin-version"],
    };
    if !needs.iter().all(|need| system.join(need).exists()) {
        return Err(Failure::new(format!(
            "{} isn't a system this machine can switch to",
            system.display()
        )));
    }
    let mut info = system::nix(config);
    // The format named, since a bare --json is to become an error; a Nix
    // too old to know the flag refuses, which shuts this door, not opens it.
    info.args(["path-info", "--json", "--json-format", "1"]);
    let said = run::output(
        info,
        "reading what the store holds of the built system",
        [system],
    )
    .map_err(what_nix_said)?;
    match content_addressed(&said, system) {
        Ok(false) => {}
        // Nix counts a content-addressed path as signed by everyone, so
        // its signatures say nothing of who built it.
        Ok(true) => {
            return Err(Failure::new(format!(
                "{} is content-addressed, which Nix takes as signed by any key",
                system.display()
            )));
        }
        Err(why) => {
            return Err(Failure::new(format!(
                "what the store holds of the built system didn't read: {why}"
            )));
        }
    }
    // One signature needed, so a path this machine's store trusts for
    // having built it isn't let through on that alone; only the keys
    // named count, not one the machine signs with itself.
    let mut verify = system::nix(config);
    verify.args([
        "store",
        "verify",
        "--no-contents",
        "--sigs-needed",
        "1",
        "--option",
        "trusted-public-keys",
        &config.trusted_builders.join(" "),
        "--option",
        "secret-key-files",
        "",
    ]);
    run::output(
        verify,
        "checking the built system is signed by a key this machine trusts",
        [system],
    )
    .map(|_| ())
    .map_err(what_nix_said)
}

/// `failure` with what Nix said of it in its why: its first error, or
/// else its last line, since an unsigned path, a key Nix can't read and a
/// daemon that didn't answer otherwise all read alike.
fn what_nix_said(failure: Failure) -> Failure {
    let said = failure
        .lines
        .iter()
        .find(|line| line.starts_with("error:"))
        .or_else(|| failure.lines.last())
        .cloned();
    match said {
        Some(said) => Failure {
            why: format!("{}{NIX_SAID}{said}", failure.why),
            lines: failure.lines,
        },
        None => failure,
    }
}

/// The file at a system's top naming main's commit it was built from, as
/// 40 lowercase hex with no newline, which a machine's configuration
/// writes where its builder gives one: read as text, so judging a system
/// runs nothing it holds.
pub const BUILT_FROM: &str = "built-from";

/// The file at a system's top naming the commit each input the machine
/// follows was built at, as a JSON object of 40 lowercase hex by the
/// input's name, `{}` or no file where it follows none. Main's commit
/// alone would let a system built with an older input than the machine
/// last followed step that input back, and the next update find it
/// unchanged.
pub const BUILT_WITH: &str = "built-with";

/// What a system built elsewhere says of itself in its own files.
pub struct Says {
    /// Main's commit it was built from.
    pub commit: String,
    /// Each followed input's commit it was built with.
    pub followed: Followed,
}

/// What `system` says it was built from, when it says it's this
/// machine's and was built from `own`, the commit the ask names;
/// otherwise why it's refused. A key that signs every commit's system has
/// signed each older one and each other machine's too, so the signature
/// alone lets an asker step a machine back or across; what the system
/// says closes both, once `update` judges it against main. Only files are
/// read, so nothing here reaches the network and nothing the system holds
/// runs.
pub fn says(config: &Config, system: &Path, own: &str) -> Result<Says, String> {
    let shown = system.display();
    // A machine whose own system names none can't tell another's from its
    // own, so the door is shut there rather than matching none to none.
    let Some(here) = machine(&config.profile) else {
        return Err(format!(
            "this machine's system names no machine in its etc/hostname, so a {SYSTEM} built \
             elsewhere can't be shown to be its; ask without one"
        ));
    };
    let asked = machine(system);
    if asked.as_deref() != Some(here.as_str()) {
        let asked = asked.map_or_else(|| "no machine".to_owned(), |name| format!("{name:?}"));
        return Err(format!(
            "{shown} was built for {asked}, and this machine runs {here:?}'s system; ask \
             without a {SYSTEM}"
        ));
    }
    // A system without the file says nothing of its commit, which is the
    // refusal, so its failure to read is that, not a failure here.
    let Ok(said) = std::fs::read_to_string(system.join(BUILT_FROM)) else {
        return Err(format!(
            "{shown} says no commit of main it was built from in its {BUILT_FROM}, so it \
             can't be judged newer than what runs; ask without a {SYSTEM}"
        ));
    };
    // Lowercase alone, as git writes it, or the commit that runs, said in
    // capitals, would differ from the floor as a string and still descend.
    if !is_lowercase_commit(&said) {
        return Err(format!(
            "{shown}'s {BUILT_FROM} says {said:?}, which isn't a whole commit in lowercase; \
             ask without a {SYSTEM}"
        ));
    }
    if said != own {
        return Err(format!(
            "{shown} says it was built from {}, and the ask names {}; ask naming the one it says",
            git::short(&said),
            git::short(own)
        ));
    }
    // A built-with that isn't there truly holds nothing: the system says it
    // followed no input, which only a machine that follows nothing takes.
    let followed = match std::fs::read_to_string(system.join(BUILT_WITH)) {
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Followed::new(),
        Err(error) => {
            return Err(format!(
                "{shown}'s {BUILT_WITH} couldn't be read: {error}; ask without a {SYSTEM}"
            ));
        }
        Ok(text) => match serde_json::from_str::<Followed>(&text) {
            Ok(followed) if followed.values().all(|commit| is_lowercase_commit(commit)) => followed,
            _ => {
                return Err(format!(
                    "{shown}'s {BUILT_WITH} isn't a JSON object of each input's whole commit \
                     in lowercase; ask without a {SYSTEM}"
                ));
            }
        },
    };
    Ok(Says {
        commit: said,
        followed,
    })
}

/// Whether `word` is a whole commit as git writes it: 40 hex, lowercase.
pub(crate) fn is_lowercase_commit(word: &str) -> bool {
    held::is_commit(word) && !word.bytes().any(|b| b.is_ascii_uppercase())
}

/// The machine whose system `system` is, by the host name it sets, if it
/// sets one: a system that sets none, or an empty one, reads as none.
fn machine(system: &Path) -> Option<String> {
    // An unreadable name is no name, which the door refuses.
    std::fs::read_to_string(system.join("etc/hostname"))
        .ok()
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
}

/// Keeps `system` from being collected while its switch waits, linked as
/// `link` the way a build here keeps what it built.
pub fn keep(config: &Config, system: &Path, link: &Path) -> Result<(), Failure> {
    let mut nix = system::nix(config);
    nix.args(["build", "--offline", "--out-link"]).arg(link);
    run::output(nix, "keeping the built system", [system])
        .map(|_| ())
        .map_err(what_nix_said)
}

/// What an ask's `word` for `name` stands for, if it fits: for `system`,
/// a store path as it was written; for `held`, whole seconds of at most
/// twelve digits, in base ten; for any other, a commit's full id, in
/// lower case.
pub fn at_value(name: &str, word: &str) -> Option<String> {
    if name == SYSTEM {
        is_store_path(word).then(|| word.to_owned())
    } else if name == HELD_FOR {
        if word.is_empty() || word.len() > 12 || !word.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let digits = word.trim_start_matches('0');
        Some(if digits.is_empty() { "0" } else { digits }.to_owned())
    } else {
        held::is_commit(word).then(|| word.to_ascii_lowercase())
    }
}

/// Whether `word` names a store path itself, as `/nix/store/HASH-NAME`,
/// with nothing below it: a hash in Nix's own base-32 letters and a name
/// in the letters Nix allows in one, so what an ask names is a path and
/// nothing a journal line would carry otherwise.
pub fn is_store_path(word: &str) -> bool {
    let Some((hash, name)) = word
        .strip_prefix("/nix/store/")
        .and_then(|rest| rest.split_at_checked(32))
    else {
        return false;
    };
    let named = name.strip_prefix('-').is_some_and(|name| {
        !name.is_empty()
            && !name.starts_with('.')
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+-._?=".contains(&b))
    });
    named
        && hash
            .bytes()
            .all(|b| b"0123456789abcdfghijklmnpqrsvwxyz".contains(&b))
}

/// Whether `key` reads as a Nix public key, `name:base64`.
fn is_public_key(key: &str) -> bool {
    key.split_once(':').is_some_and(|(name, key)| {
        !name.is_empty()
            && !key.is_empty()
            && key
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b))
    })
}

/// Whether what `nix path-info --json` said of `path` calls it
/// content-addressed: a list of objects each naming its path, as older Nix
/// gives, or an object keyed by path, as newer Nix does, any with a `ca`
/// that isn't null. Any other shape, a path other than the one asked, or
/// an info with no `narHash` or no `ca` is an error rather than an answer,
/// since this read alone stops a path anyone may add passing as signed.
fn content_addressed(said: &str, path: &Path) -> Result<bool, String> {
    let shown: serde_json::Value = serde_json::from_str(said).map_err(|e| e.to_string())?;
    let path = path.to_string_lossy();
    let infos: Vec<(Option<&str>, &serde_json::Value)> = match &shown {
        serde_json::Value::Array(infos) => infos
            .iter()
            .map(|info| (info.get("path").and_then(|p| p.as_str()), info))
            .collect(),
        serde_json::Value::Object(infos) => infos
            .iter()
            .map(|(named, info)| (Some(named.as_str()), info))
            .collect(),
        _ => return Err("neither a list nor an object".to_owned()),
    };
    if infos.is_empty() {
        return Err("it names no path".to_owned());
    }
    let mut addressed = false;
    for (named, info) in infos {
        if named != Some(path.as_ref()) {
            return Err(format!("it names {named:?}, not {path}"));
        }
        if info.get("narHash").is_none() {
            return Err(format!("what it says of {path} isn't a path's info"));
        }
        let Some(ca) = info.get("ca") else {
            return Err(format!(
                "it doesn't say whether {path} is content-addressed"
            ));
        };
        addressed |= !ca.is_null();
    }
    Ok(addressed)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ASKED: &str = "/nix/store/a-nixos-system";

    fn addressed(said: &str) -> Result<bool, String> {
        content_addressed(said, Path::new(ASKED))
    }

    #[test]
    fn a_path_is_content_addressed_in_either_shape_nix_gives() {
        let older = format!(r#"[{{"path":"{ASKED}","narHash":"h","ca":"fixed:r:sha256:abc"}}]"#);
        let newer = format!(r#"{{"{ASKED}":{{"narHash":"h","ca":"text:sha256:abc"}}}}"#);
        assert_eq!(
            addressed(&older),
            Ok(true),
            "the older list's content address wasn't seen"
        );
        assert_eq!(
            addressed(&newer),
            Ok(true),
            "the newer object's content address wasn't seen"
        );
    }

    #[test]
    fn a_built_path_isnt_content_addressed() {
        let said = format!(r#"{{"{ASKED}":{{"narHash":"h","ca":null}}}}"#);
        assert_eq!(
            addressed(&said),
            Ok(false),
            "a null content address was read as one"
        );
    }

    #[test]
    fn what_isnt_the_asked_paths_info_says_so() {
        let other = r#"{"/nix/store/b-nixos-system":{"narHash":"h","ca":null}}"#.to_owned();
        let wrapped = format!(r#"{{"version":2,"info":{{"{ASKED}":{{"ca":"text:sha256:abc"}}}}}}"#);
        let no_hash = format!(r#"{{"{ASKED}":{{"ca":null}}}}"#);
        let no_ca = format!(r#"[{{"path":"{ASKED}","narHash":"h"}}]"#);
        let unnamed = r#"[{"narHash":"h","ca":null}]"#.to_owned();
        for said in [
            "not json".to_owned(),
            "3".to_owned(),
            "[]".to_owned(),
            "{}".to_owned(),
            other,
            wrapped,
            no_hash,
            no_ca,
            unnamed,
        ] {
            assert!(
                addressed(&said).is_err(),
                "{said:?} was read as the asked path's info"
            );
        }
    }

    #[test]
    fn a_store_path_is_a_hash_and_a_name_with_nothing_below() {
        let hash = "0123456789abcdfghijklmnpqrsvwxyz";
        let system = format!("/nix/store/{hash}-nixos-system-A_b+26.11");
        assert!(
            is_store_path(&system),
            "{system:?} wasn't read as a store path"
        );
        let n = "n".repeat(32);
        for path in [
            format!("/nix/store/{}-nixos-system", "N".repeat(32)),
            format!("/nix/store/{}-nixos-system", "e".repeat(32)),
            format!("{system}/bin/switch-to-configuration"),
            "/nix/store/nnnn-nixos-system".to_owned(),
            format!("/nix/store/{n}"),
            format!("/nix/store/{n}-"),
            format!("/nix/store/{n}-nixos\u{1b}[2J"),
            format!("/nix/store/{n}-.nixos-system"),
            format!("/tmp/{n}-nixos-system"),
        ] {
            assert!(!is_store_path(&path), "{path:?} was read as a store path");
        }
    }

    #[test]
    fn a_public_key_is_a_name_and_base64() {
        assert!(
            is_public_key("builder-1:6Ux3vGtMbb0Kc+/Lp5=="),
            "a name and base64 wasn't read as a public key"
        );
        for key in ["builder-1", "builder-1:", ":c2ln", "builder-1:c2ln!"] {
            assert!(!is_public_key(key), "{key:?} was read as a public key");
        }
    }
}
