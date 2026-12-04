//! A switch's hold on new runs. A switch restarts the builders' servers,
//! and a restarted server ends the link under any run that goes through
//! it, so the switch applies only at a minute when nothing is lent. On 3
//! December a hold asked by word let nine runs start or run on past it,
//! five of them after it, and the switch built at 21:05 waited past 21:50.
//!
//! So whoever switches writes a marker, `held` in nix-offload's state
//! folder, holding a line saying who holds it and why, and takes it away
//! when the switch is live. A `there` started while it stands waits, saying
//! so once, and starts only when it's gone; one already running goes on,
//! as the switch waits for those anyway. A run sent first (`--first`) goes
//! on regardless, since the switch's owner leaves those out. A marker older
//! than [`STALE`] is taken as forgotten, said and passed, so a switch that
//! died before lifting it holds no build for longer.

use std::fs;
use std::path::Path;
use std::thread;
use std::time::{Duration, SystemTime};

/// How old a marker may be before it's taken as left behind: a switch
/// takes about 15 minutes, and waiting out its running lends about an hour
/// more at worst.
pub const STALE: Duration = Duration::from_secs(2 * 60 * 60);

/// How often a held run looks again.
pub const EVERY: Duration = Duration::from_secs(15);

/// How a run came through a hold: never held, held until it lifted, or
/// passed a marker too old to be meant.
#[derive(Debug, PartialEq, Eq)]
pub enum Waited {
    Free,
    Lifted,
    Stale(String),
}

/// Why `marker` holds a run that waits for nothing (`--never-ask`), so it
/// ends at once as untaken; none when no marker stands, or one older than
/// `stale` does.
pub fn holds(marker: &Path, stale: Duration) -> Option<String> {
    standing(marker)
        .filter(|(_, age)| *age < stale)
        .map(|(why, _)| why)
}

/// Waits while `marker` stands and is younger than `stale`, looking again
/// each `every`, and says why to `say` once, when it first finds one.
pub fn waits_out(
    marker: &Path,
    every: Duration,
    stale: Duration,
    mut say: impl FnMut(&str),
) -> Waited {
    let mut held = false;
    loop {
        let Some((why, age)) = standing(marker) else {
            return if held { Waited::Lifted } else { Waited::Free };
        };
        if age >= stale {
            return Waited::Stale(why);
        }
        if !held {
            say(&why);
            held = true;
        }
        thread::sleep(every);
    }
}

/// What a standing marker says, its first line or a plain word when it's
/// empty, and how old it is; none when there's no marker. It's read as
/// the lender's own hold is ([`crate::read_held`]): so far and no more,
/// and never through a link or from what isn't a plain file, which a read
/// could wait on for ever; such a marker, or one that can't be read, holds
/// still, saying why. A marker whose age can't be read counts as new, so
/// it holds rather than being passed.
fn standing(marker: &Path) -> Option<(String, Duration)> {
    let why = match crate::read_held(marker) {
        Ok(None) => return None,
        Ok(Some(said)) => said
            .lines()
            .map(str::trim)
            .find(|line| !line.is_empty())
            .unwrap_or("a switch holds new runs")
            .to_owned(),
        Err(why) => format!("{why}, so it holds"),
    };
    let age = fs::symlink_metadata(marker)
        .and_then(|metadata| metadata.modified())
        .ok()
        .and_then(|at| SystemTime::now().duration_since(at).ok())
        .unwrap_or_default();
    Some((why, age))
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUICK: Duration = Duration::from_millis(10);

    #[test]
    fn a_run_with_no_marker_goes_at_once_and_says_nothing() {
        let folder = tempfile::tempdir().expect("a temporary folder is made");
        let mut said = Vec::new();
        let waited = waits_out(&folder.path().join("held"), QUICK, STALE, |why| {
            said.push(why.to_owned());
        });
        assert_eq!(waited, Waited::Free, "nothing holds a run with no marker");
        assert!(
            said.is_empty(),
            "a run nothing holds says nothing: {said:?}"
        );
    }

    #[test]
    fn a_run_waits_while_the_marker_stands_and_goes_once_it_is_lifted() {
        let folder = tempfile::tempdir().expect("a temporary folder is made");
        let marker = folder.path().join("held");
        fs::write(&marker, "16V6F4's switch, live about 22:05\n").expect("the marker is written");
        let lifting = marker.clone();
        let lifter = thread::spawn(move || {
            thread::sleep(Duration::from_millis(200));
            fs::remove_file(lifting).expect("the marker is lifted");
        });
        let mut said = Vec::new();
        let waited = waits_out(&marker, QUICK, STALE, |why| said.push(why.to_owned()));
        lifter.join().expect("the lifter ends");
        assert_eq!(
            waited,
            Waited::Lifted,
            "the run goes once the marker is gone"
        );
        assert_eq!(
            said,
            ["16V6F4's switch, live about 22:05"],
            "the run says the marker's line once, however long it waits"
        );
    }

    #[test]
    fn a_marker_older_than_stale_is_passed_and_named() {
        let folder = tempfile::tempdir().expect("a temporary folder is made");
        let marker = folder.path().join("held");
        fs::write(&marker, "\n  a switch that died  \n").expect("the marker is written");
        let three_hours_ago = SystemTime::now() - Duration::from_secs(3 * 60 * 60);
        fs::File::options()
            .write(true)
            .open(&marker)
            .and_then(|file| file.set_modified(three_hours_ago))
            .expect("the marker is made three hours old");
        assert_eq!(
            holds(&marker, STALE),
            None,
            "a stale marker refuses nothing"
        );
        let waited = waits_out(&marker, QUICK, STALE, |why| {
            panic!("a stale marker holds nothing, so it isn't said as holding: {why}")
        });
        assert_eq!(
            waited,
            Waited::Stale("a switch that died".to_owned()),
            "a stale marker is passed, naming its first line that says anything"
        );
    }

    #[test]
    fn a_marker_holds_a_run_that_waits_for_nothing_saying_why() {
        let folder = tempfile::tempdir().expect("a temporary folder is made");
        let marker = folder.path().join("held");
        assert_eq!(holds(&marker, STALE), None, "no marker holds nothing");
        fs::write(&marker, "16V6F4's switch\n").expect("the marker is written");
        assert_eq!(
            holds(&marker, STALE).as_deref(),
            Some("16V6F4's switch"),
            "a fresh marker holds a run that waits for nothing, at once"
        );
    }

    #[test]
    fn a_marker_that_is_a_link_holds_without_being_read_through() {
        let folder = tempfile::tempdir().expect("a temporary folder is made");
        let elsewhere = folder.path().join("elsewhere");
        fs::write(&elsewhere, "a line its owner didn't write\n").expect("the target is written");
        let marker = folder.path().join("held");
        std::os::unix::fs::symlink(&elsewhere, &marker).expect("the link is made");
        let why = holds(&marker, STALE).expect("a link holds still");
        assert!(
            why.contains("isn't a plain file") && why.ends_with("so it holds"),
            "a link is said as what it is, never read through: {why}"
        );
    }

    #[test]
    fn an_empty_marker_still_holds_and_says_a_switch_holds_it() {
        let folder = tempfile::tempdir().expect("a temporary folder is made");
        let marker = folder.path().join("held");
        fs::write(&marker, "").expect("the marker is written");
        let lifting = marker.clone();
        let lifter = thread::spawn(move || {
            thread::sleep(Duration::from_millis(100));
            fs::remove_file(lifting).expect("the marker is lifted");
        });
        let mut said = Vec::new();
        let waited = waits_out(&marker, QUICK, STALE, |why| said.push(why.to_owned()));
        lifter.join().expect("the lifter ends");
        assert_eq!(
            waited,
            Waited::Lifted,
            "an empty marker holds until it's lifted"
        );
        assert_eq!(
            said,
            ["a switch holds new runs"],
            "an empty marker is said plainly"
        );
    }
}
