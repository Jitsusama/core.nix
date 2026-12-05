//! Whether a system built elsewhere may be switched to without building
//! it here: it's in the store, one this machine's kind can switch to, not
//! content-addressed, and Nix verifies a signature on it by a public key
//! `trusted_builders` names. The signature stands for its key holder's
//! word that the system is what this machine's main builds, so a key goes
//! in the list only when it signs nothing else: never a builder daemon's
//! key, which signs every path it builds for anyone who asks.

use crate::config::{Config, Kind};
use crate::held;
use crate::run::{self, Failure};
use crate::system;
use crate::update::SYSTEM;
use std::path::Path;

/// Why `system` mustn't be switched to as built elsewhere, if it mustn't.
pub fn built_by_a_trusted_builder(config: &Config, system: &Path) -> Result<(), Failure> {
    if config.trusted_builders.is_empty() {
        return Err(Failure::new(
            "this machine names no trusted builder, so a system built elsewhere isn't \
             switched to; the module's trustedBuilders names their public keys",
        ));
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
    )?;
    match content_addressed(&said) {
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
}

/// What an ask's `word` for `name` stands for, if it fits: for `system`,
/// a store path as it was written; for any other, a commit's full id, in
/// lower case.
pub fn at_value(name: &str, word: &str) -> Option<String> {
    if name == SYSTEM {
        is_store_path(word).then(|| word.to_owned())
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

/// Whether what `nix path-info --json` said of one path calls it
/// content-addressed: a list of objects, as older Nix gives, or an object
/// keyed by path, as newer Nix does, any with a `ca` that isn't null.
fn content_addressed(said: &str) -> Result<bool, String> {
    let shown: serde_json::Value = serde_json::from_str(said).map_err(|e| e.to_string())?;
    let infos: Vec<&serde_json::Value> = match &shown {
        serde_json::Value::Array(infos) => infos.iter().collect(),
        serde_json::Value::Object(infos) => infos.values().collect(),
        _ => return Err("neither a list nor an object".to_owned()),
    };
    if infos.is_empty() {
        return Err("it names no path".to_owned());
    }
    Ok(infos
        .iter()
        .any(|info| info.get("ca").is_some_and(|ca| !ca.is_null())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_path_is_content_addressed_in_either_shape_nix_gives() {
        let older = r#"[{"path":"/nix/store/a-nixos-system","ca":"fixed:r:sha256:abc"}]"#;
        let newer = r#"{"/nix/store/a-nixos-system":{"ca":"text:sha256:abc"}}"#;
        assert_eq!(
            content_addressed(older),
            Ok(true),
            "the older list's content address wasn't seen"
        );
        assert_eq!(
            content_addressed(newer),
            Ok(true),
            "the newer object's content address wasn't seen"
        );
    }

    #[test]
    fn a_built_path_isnt_content_addressed() {
        assert_eq!(
            content_addressed(r#"{"/nix/store/a-nixos-system":{"ca":null}}"#),
            Ok(false),
            "a null content address was read as one"
        );
        assert_eq!(
            content_addressed(r#"[{"path":"/nix/store/a-nixos-system"}]"#),
            Ok(false),
            "a path with no content address was read as having one"
        );
    }

    #[test]
    fn what_names_no_path_says_so() {
        for said in ["not json", "3", "[]", "{}"] {
            assert!(
                content_addressed(said).is_err(),
                "{said:?} was read as a path's info"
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
