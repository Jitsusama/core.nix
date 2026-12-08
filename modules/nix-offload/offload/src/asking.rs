//! Keeping every ssh nix-offload starts, its own and the ones under the
//! Nix it runs, from asking anyone anything. A copy up's Nix pins the
//! builder's host key in a file under its `TMPDIR`, and its ssh reads it
//! there. At 22:37 on 21 November something emptied /tmp under the copies
//! running then, the files went, and each copy's ssh, with no tty but the
//! user manager's `SSH_ASKPASS` and `DISPLAY`, asked Joel on his screen
//! whether to trust the builder: about 22 dialogs in six minutes. Told
//! never to ask and to trust only a key it was given, ssh refuses the
//! builder instead, which the run reads as a lost one and sends again.
//!
//! Where it stops: this governs ssh's own questions, about host keys and
//! passphrases. An ssh agent asks through its own environment, so one
//! that wants a PIN still can: nix-offload's own ssh to a lent builder
//! keeps the agent out with the builder's own key ([`crate::there::reach`]),
//! but a Nix copy, given only `ssh-key=`, may still offer the agent's keys,
//! and so may a `git fetch` over ssh. Strict checking reaches every Nix
//! that nix-offload or a program it starts runs (a lender's helper, its
//! `--tell` and `free` programs), nearby machines' copies too, whose stores
//! pin no key, so a nearby machine is reached only while its key is in
//! `known_hosts` under the name it's given. nix-offload's own ssh to a
//! nearby machine checks the same way ([`crate::there::reaching`]), so a
//! host whose key isn't held is refused before anything is built there.
//! A helper a lender started before this ran keeps its old environment
//! until its builder is given back.

use std::env;
use std::ffi::OsStr;

/// What every ssh under Nix is told ahead of anything else: never ask,
/// and connect only to a host whose key it already holds.
pub const NEVER_ASKS: &str = "-o BatchMode=yes -o StrictHostKeyChecking=yes";

/// `NIX_SSHOPTS` as `given`, with [`NEVER_ASKS`] ahead of it, since ssh
/// keeps the first value it reads for each option, so nothing given can
/// make it ask or skip checking a host's key. It can still name another
/// known hosts file, which only whoever sets the environment can do. One
/// that already starts with it is kept as it is, as one nix-offload run
/// starting another gives it.
pub fn sshopts(given: Option<&str>) -> String {
    match given.map(str::trim) {
        Some(given) if given.starts_with(NEVER_ASKS) => given.to_owned(),
        Some(given) if !given.is_empty() => format!("{NEVER_ASKS} {given}"),
        _ => NEVER_ASKS.to_owned(),
    }
}

/// The names [`never_ask`] sets, for what is started with only the names
/// this was: a door's daemon (`door.rs`).
pub const SET: [&str; 3] = ["SSH_ASKPASS", "SSH_ASKPASS_REQUIRE", "NIX_SSHOPTS"];

/// Sets this process's environment so that nothing it starts asks anyone:
/// no askpass for any ssh, and [`sshopts_of`] for every ssh under Nix.
/// `SSH_ASKPASS` is set empty rather than removed,
/// since an ssh with none set falls back to its built-in askpass for
/// notices, such as a security key's touch, and stops at an empty one.
///
/// # Safety
///
/// It changes the environment, so it must be called before any thread
/// starts, as `main` calls it first.
pub unsafe fn never_ask() {
    let sshopts = sshopts_of(env::var_os("NIX_SSHOPTS").as_deref());
    // SAFETY: the caller calls this before any thread starts, so nothing
    // reads the environment while it changes.
    unsafe {
        env::set_var("SSH_ASKPASS", "");
        env::set_var("SSH_ASKPASS_REQUIRE", "never");
        env::set_var("NIX_SSHOPTS", sshopts);
    }
}

/// [`sshopts`] of a `NIX_SSHOPTS` that may not be text, read with its
/// stray bytes replaced, since every copy reads it back as text and would
/// otherwise drop it, and [`NEVER_ASKS`] with it.
fn sshopts_of(given: Option<&OsStr>) -> String {
    sshopts(given.map(OsStr::to_string_lossy).as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::ffi::OsStrExt;

    #[test]
    fn options_that_arent_text_are_still_told_never_to_ask() {
        let given = OsStr::from_bytes(b"-o ServerAliveCountMax=40 -o User=b\xff");
        let told = sshopts_of(Some(given));
        assert!(
            told.starts_with(&format!("{NEVER_ASKS} -o ServerAliveCountMax=40")),
            "{told}"
        );
    }

    #[test]
    fn nothing_given_is_told_never_to_ask() {
        assert_eq!(sshopts(None), NEVER_ASKS);
        assert_eq!(sshopts(Some("  ")), NEVER_ASKS);
    }

    #[test]
    fn what_is_given_comes_after_never_asking_so_it_cant_loosen_it() {
        let given = "-o StrictHostKeyChecking=no -o ServerAliveCountMax=40";
        assert_eq!(sshopts(Some(given)), format!("{NEVER_ASKS} {given}"));
    }

    #[test]
    fn options_already_told_never_to_ask_are_kept_as_they_are() {
        let given = format!("{NEVER_ASKS} -o ServerAliveCountMax=40");
        assert_eq!(sshopts(Some(&given)), given);
    }
}
