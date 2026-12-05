//! Whether a system built elsewhere may be switched to without building
//! it here: it's in the store, one this machine's kind can switch to, and
//! signed by a builder whose key `trusted_builders` names. The signature
//! stands for the builder's word that the system is what the ask's
//! commits build, so a key goes in the list only for a builder that
//! builds this machine's systems from those commits and nothing else.

use crate::config::{Config, Kind};
use crate::run::{self, Failure};
use crate::system;
use std::path::Path;

/// Why `system` mustn't be switched to as built elsewhere, if it mustn't.
pub fn built_by_a_trusted_builder(config: &Config, system: &Path) -> Result<(), Failure> {
    if config.trusted_builders.is_empty() {
        return Err(Failure::new(
            "this machine names no trusted builder, so a system built elsewhere isn't \
             switched to; the module's trustedBuilders names their keys",
        ));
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
    info.args(["path-info", "--json", "--sigs"]);
    let said = run::output(info, "reading the built system's signatures", [system])?;
    let keys = signers(&said)
        .map_err(|why| Failure::new(format!("the built system's signatures didn't read: {why}")))?;
    if keys
        .iter()
        .any(|key| config.trusted_builders.iter().any(|trusted| trusted == key))
    {
        Ok(())
    } else {
        Err(Failure::new(format!(
            "{} is signed by {}, and no key this machine trusts to build its systems",
            system.display(),
            if keys.is_empty() {
                "nothing".to_owned()
            } else {
                keys.join(", ")
            }
        )))
    }
}

/// The names of the keys that signed what `nix path-info --json --sigs`
/// said of one path: a list of objects, as older Nix gives, or an object
/// keyed by path, as newer Nix does.
fn signers(said: &str) -> Result<Vec<String>, String> {
    let shown: serde_json::Value = serde_json::from_str(said).map_err(|e| e.to_string())?;
    let infos: Vec<&serde_json::Value> = match &shown {
        serde_json::Value::Array(infos) => infos.iter().collect(),
        serde_json::Value::Object(infos) => infos.values().collect(),
        _ => return Err("neither a list nor an object".to_owned()),
    };
    let mut keys: Vec<String> = infos
        .iter()
        .filter_map(|info| info.get("signatures")?.as_array())
        .flatten()
        .filter_map(|signature| signature.as_str()?.split_once(':'))
        .map(|(key, _)| key.to_owned())
        .collect();
    keys.sort();
    keys.dedup();
    Ok(keys)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_signer_is_read_from_either_shape_nix_gives() {
        let older = r#"[{"path":"/nix/store/a-nixos-system","signatures":["room-2:c2ln","cache.nixos.org-1:c2ln"]}]"#;
        let newer = r#"{"/nix/store/a-nixos-system":{"signatures":["room-2:c2ln"]}}"#;
        assert_eq!(
            signers(older),
            Ok(vec!["cache.nixos.org-1".to_owned(), "room-2".to_owned()]),
            "the older list's signers weren't each read once, sorted"
        );
        assert_eq!(
            signers(newer),
            Ok(vec!["room-2".to_owned()]),
            "the newer object's signer wasn't read"
        );
    }

    #[test]
    fn a_path_with_no_signature_has_no_signer() {
        assert_eq!(
            signers(r#"{"/nix/store/a-nixos-system":{"signatures":[]}}"#),
            Ok(Vec::new()),
            "an unsigned path was read as signed"
        );
        assert_eq!(
            signers(r#"{"/nix/store/a-nixos-system":{}}"#),
            Ok(Vec::new()),
            "a path without signatures was read as signed"
        );
    }

    #[test]
    fn what_isnt_json_says_so() {
        assert!(
            signers("not json").is_err(),
            "words that aren't JSON were read as signers"
        );
        assert!(signers("3").is_err(), "a number was read as a path's info");
    }
}
