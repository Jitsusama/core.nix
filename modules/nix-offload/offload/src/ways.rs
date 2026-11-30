//! Each lent builder's own way: a port of this machine's that its relay
//! listens on alone, beside the port ssh is told, which it shares with a
//! successor's. A file for each builder in its lender's `ways.d` holds
//! its address.
//!
//! A builder near its end hands over to a successor, whose relay listens
//! on the shared port, and a relay told to leave takes no new connection
//! there (`relay.rs`). So a copy back begun after the hand-over reached
//! the successor, whose host key isn't the one its build's store pins,
//! and failed: on 30 November three gates' copies back were refused so
//! ("Host key for nix-offload has changed"), each failing its run. A
//! copy back the shared port refuses tries each way noted, and ssh's
//! pinned host key lets only the builder that built through.

use std::fs;
use std::path::{Path, PathBuf};

/// The folder, in the lender's, holding a file for each builder's way.
pub const FOLDER: &str = "ways.d";

/// How the hosts a relay here stands in for start, as the machine's ssh
/// config names them, each reached on a port of this machine, and so how
/// their lenders' folders start, as /run/nix-offload-more does.
pub const RELAYED: &str = "nix-offload";

/// The file the relay whose minute of bytes goes to `moved`, a file in
/// its lender's `moving.d` named for its builder, notes its way in.
pub fn file_for(moved: &Path) -> Option<PathBuf> {
    let name = moved.file_name()?;
    let lender = moved.parent()?.parent()?;
    Some(lender.join(FOLDER).join(name))
}

/// A way noted, whose file is removed once it's dropped, as its relay
/// ends.
pub struct Noted(PathBuf);

impl Drop for Noted {
    fn drop(&mut self) {
        // One already gone leaves nothing to remove.
        let _ = fs::remove_file(&self.0);
    }
}

/// Note that the relay whose bytes go to `moved` keeps its builder's own
/// way at `to`, none when there's nowhere to note it. A way that can't be noted
/// costs only the copy back that would have needed it, so it's said and
/// the relay goes on.
pub fn note(moved: Option<&Path>, to: &str) -> Option<Noted> {
    let file = file_for(moved?)?;
    let written = file
        .parent()
        .map_or(Ok(()), fs::create_dir_all)
        .and_then(|()| fs::write(&file, format!("{to}\n")));
    match written {
        Ok(()) => Some(Noted(file)),
        Err(error) => {
            eprintln!(
                "nix-offload: couldn't note the relay's way in {}: {error}",
                file.display()
            );
            None
        }
    }
}

/// Every port on this machine a way noted by a lender beside `dir`, a
/// lender's folder, names, its own included: a run told one lender may be
/// sent to another's builder, as one told vm-6's is to the second lent
/// builder, so a copy back finds its way whichever lender sent the run.
pub fn ports(dir: &Path) -> Vec<u16> {
    let Some(parent) = dir.parent() else {
        return Vec::new();
    };
    // A folder that can't be listed notes no way, which leaves a copy back
    // to the shared port alone, as before ways were noted.
    let Ok(lenders) = fs::read_dir(parent) else {
        return Vec::new();
    };
    let mut ports: Vec<u16> = lenders
        .flatten()
        .filter(|lender| lender.file_name().to_string_lossy().starts_with(RELAYED))
        .filter_map(|lender| fs::read_dir(lender.path().join(FOLDER)).ok())
        .flatten()
        .flatten()
        // A way removed as it's read was its relay's ending, so it's none.
        .filter_map(|way| fs::read_to_string(way.path()).ok())
        .filter_map(|to| port_of(to.trim()))
        .collect();
    ports.sort_unstable();
    ports.dedup();
    ports
}

/// The port of `to`, a relay's `--to`, when it's on this machine.
fn port_of(to: &str) -> Option<u16> {
    let (host, port) = to.rsplit_once(':')?;
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
        .then(|| port.parse().ok())
        .flatten()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A fresh folder for a test named `name`.
    fn scratch(name: &str) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("nix-offload-ways-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).expect("the test's folder is made");
        root
    }

    #[test]
    fn a_relay_notes_its_way_beside_its_builders_moving_file_until_it_ends() {
        let root = scratch("noted");
        let moved = root.join("nix-offload/moving.d/lend-1");
        let noted = note(Some(&moved), "localhost:32933");
        let file = root.join("nix-offload/ways.d/lend-1");
        assert_eq!(
            fs::read_to_string(&file).ok().as_deref(),
            Some("localhost:32933\n")
        );
        drop(noted);
        assert!(!file.exists(), "the way goes with its relay");
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_relay_with_no_moving_file_notes_nothing() {
        assert!(note(None, "localhost:1").is_none(), "nowhere to note it");
    }

    #[test]
    fn every_lenders_ways_on_this_machine_are_found_once() {
        let root = scratch("ports");
        let way = |lender: &str, name: &str, to: &str| {
            let folder = root.join(lender).join(FOLDER);
            fs::create_dir_all(&folder).expect("a lender's ways");
            fs::write(folder.join(name), format!("{to}\n")).expect("a way");
        };
        way("nix-offload", "lend-1", "localhost:32933");
        way("nix-offload", "lend-2", "localhost:39137");
        way("nix-offload-more", "more-1", "localhost:39137");
        way("nix-offload-vm-6", "vm6-1", "10.0.0.2:22");
        way("other", "x", "localhost:1");
        assert_eq!(ports(&root.join("nix-offload-vm-6")), [32933, 39137]);
        let _ = fs::remove_dir_all(root);
    }
}
