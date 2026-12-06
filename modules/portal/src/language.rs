//! The key language's waits, as the portal is built with them: how long
//! a key that could begin a pair waits for its second, and how long the
//! leader waits before its verbs are named. They're said once, for
//! Neovim and every surface, in modules/keys/language.toml's timing,
//! which the portal reads as it builds (package.nix keeps that table of
//! it), so none is said again here.

use std::sync::OnceLock;
use std::time::Duration;

/// The key language, as the portal is built with it.
const LANGUAGE: &str = include_str!("../../keys/language.toml");

/// The waits the portal takes from the language.
struct Timing {
    wait: Duration,
    which_key: Duration,
}

/// The language's waits. One the language doesn't say, or says as no
/// count of milliseconds, is a fault of the build, which the tests find
/// before it ships.
fn read(language: &str) -> Timing {
    let language: toml::Table = language.parse().expect("the key language is TOML");
    let wait = |name: &str| {
        let said = language
            .get("timing")
            .and_then(|timing| timing.get(name))
            .and_then(toml::Value::as_integer)
            .and_then(|milliseconds| u64::try_from(milliseconds).ok());
        Duration::from_millis(said.unwrap_or_else(|| panic!("the language times no {name}")))
    };
    Timing {
        wait: wait("wait"),
        which_key: wait("which-key"),
    }
}

fn timing() -> &'static Timing {
    static TIMING: OnceLock<Timing> = OnceLock::new();
    TIMING.get_or_init(|| read(LANGUAGE))
}

/// How long a key that could begin a pair waits for its second: his
/// Neovim's `timeoutlen`.
pub fn wait() -> Duration {
    timing().wait
}

/// How long a waiting key waits before what can follow it is listed:
/// his which-key's delay.
pub fn which_key() -> Duration {
    timing().which_key
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waits_are_the_ones_the_language_says() {
        let made_up = read("[timing]\nwait = 7\nwhich-key = 9\nyank-flash = 11\n");
        assert_eq!(made_up.wait, Duration::from_millis(7));
        assert_eq!(made_up.which_key, Duration::from_millis(9));
    }

    #[test]
    fn the_language_built_in_times_both() {
        // Which wait is the longer is the language's to say: the leader
        // waits for its verb however long a pair's second key may take.
        assert!(
            wait() > Duration::ZERO,
            "no second key could follow its first"
        );
        let _ = which_key();
    }

    #[test]
    #[should_panic(expected = "the language times no which-key")]
    fn a_language_that_times_no_list_is_a_fault_of_the_build() {
        read("[timing]\nwait = 300\n");
    }
}
