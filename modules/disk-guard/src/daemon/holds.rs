//! The writers' hold: the mark and the call that keep the guard's own
//! reading and writing off the disk while its owner is using it.

use super::Guard;
use crate::calls::{Call, Heard, LONGEST};
use crate::giving_way::Way;
use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime};

/// The first of the `marks` that stands, where one does: a mark
/// another program leaves while it reads or writes the disk hard, of
/// which only the presence counts.
pub(super) fn standing(marks: &[PathBuf]) -> Option<&Path> {
    marks
        .iter()
        .find(|mark| fs::symlink_metadata(mark).is_ok())
        .map(PathBuf::as_path)
}

/// A pass's own look for a writers' hold: a step heeds holds as it
/// begins and looks at nothing while a pass runs, so a hold begun since
/// found the pass still reading and writing, for 20 minutes at the
/// longest. It reads what the step reads, the marks and the accounts'
/// word of a call, from the calls the step knew of.
pub(super) struct Looks {
    marks: Vec<PathBuf>,
    /// The folder the accounts' runtime folders lie under.
    runtimes: Option<PathBuf>,
    call: RefCell<Call>,
    /// The step's monotonic time as the pass began, and when that was.
    began: (f64, Instant),
}

impl Looks {
    /// For a pass begun at the monotonic time `now`, with the `call`
    /// the guard's step last knew of.
    pub(super) fn new(marks: &[PathBuf], runtimes: Option<&Path>, call: Call, now: f64) -> Self {
        Looks {
            marks: marks.to_vec(),
            runtimes: runtimes.map(Path::to_owned),
            call: RefCell::new(call),
            began: (now, Instant::now()),
        }
    }

    /// The hold that stands now, where one does, by the file that
    /// keeps it: a mark first, and else the account's file that says a
    /// call is on.
    pub(super) fn held(&self) -> Option<Way> {
        if let Some(mark) = standing(&self.marks) {
            return Some(Way::Mark(mark.to_owned()));
        }
        let runtimes = self.runtimes.as_ref()?;
        let now = self.began.0 + self.began.1.elapsed().as_secs_f64();
        let heard = crate::calls::heard(runtimes, SystemTime::now());
        let mut call = self.call.borrow_mut();
        call.look(&heard, now);
        let file = call.file(now).filter(|_| call.holds(now));
        file.map(|file| Way::Call(file.to_owned()))
    }
}

impl Guard {
    /// What a pass begun at the monotonic time `now` looks for a
    /// writers' hold with.
    pub(super) fn looks_for_holds(&self, now: f64) -> Looks {
        let runtimes = self.config.calls_heard.as_deref();
        Looks::new(&self.config.writer_holds, runtimes, self.call.clone(), now)
    }

    /// Notes whether a writers' hold stands, and says so in the log as one
    /// begins and ends: a mark another program leaves while the disk's
    /// writes must wait for what Joel is using, of which only the presence
    /// counts, or a call an account's calls-heard says is on, at the
    /// monotonic time `now`.
    pub(super) fn heed_holds(&mut self, now: f64) {
        let mark = standing(&self.config.writer_holds);
        let heard = self
            .config
            .calls_heard
            .as_ref()
            .map_or_else(Heard::default, |runtimes| {
                crate::calls::heard(runtimes, SystemTime::now())
            });
        self.call.look(&heard, now);
        let held = mark.is_some() || self.call.holds(now);
        if held != self.writers_held {
            let holds = "so no pass, listing, collection, measure or walk for the marks \
                         starts short of nearly full";
            match (mark, self.call.file(now)) {
                (Some(mark), _) => say!("disk-guard: {} stands, {holds}", mark.display()),
                (None, Some(file)) if held => {
                    say!(
                        "disk-guard: a call is on, as {} says, {holds}",
                        file.display()
                    );
                }
                (None, Some(file)) => say!(
                    "disk-guard: {} has said a call is on for {} hours, so the writers' hold \
                     is over until it has said otherwise",
                    file.display(),
                    LONGEST / 3600.0
                ),
                (None, None) => say!("disk-guard: the writers' hold is over"),
            }
        }
        self.writers_held = held;
    }
}

#[cfg(test)]
mod tests {
    use super::Looks;
    use crate::calls::{Call, LONGEST, heard};
    use crate::giving_way::Way;
    use std::fs;
    use std::time::SystemTime;

    // A step heeds holds as it begins, so a pass under way was the one
    // thing a hold begun since still found at work.
    #[test]
    fn a_pass_finds_a_mark_made_since_it_began_by_the_mark_s_file() {
        let dir = tempfile::tempdir().unwrap();
        let marks = [dir.path().join("first"), dir.path().join("second")];
        let looks = Looks::new(&marks, None, Call::default(), 0.0);
        assert_eq!(
            looks.held(),
            None,
            "a pass found a hold where no mark stood"
        );
        fs::write(&marks[1], "").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Mark(marks[1].clone())),
            "a pass didn't find the mark made since it began"
        );
        fs::remove_file(&marks[1]).unwrap();
        assert_eq!(looks.held(), None, "a pass found a mark since taken down");
    }

    #[test]
    fn a_pass_finds_a_call_begun_since_it_began_by_the_account_s_file() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        let file = account.join("calls-heard");
        let looks = Looks::new(&[], Some(dir.path()), Call::default(), 0.0);
        assert_eq!(looks.held(), None, "a pass found a call no account said");
        fs::write(&file, "off\n").unwrap();
        assert_eq!(
            looks.held(),
            None,
            "a pass found a call its account says is off"
        );
        fs::write(&file, "on\n").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Call(file.clone())),
            "a pass didn't find the call begun since it began, as a call"
        );
    }

    // A mark is somebody's word that writers work, and a call is only
    // what an account's file says: where both stand, the pass names
    // the mark, and its reader says a writers' hold and not a call.
    #[test]
    fn a_pass_under_a_mark_and_a_call_names_the_mark() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        let marks = [dir.path().join("mark")];
        let looks = Looks::new(&marks, Some(dir.path()), Call::default(), 0.0);
        fs::write(account.join("calls-heard"), "on\n").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Call(account.join("calls-heard"))),
            "a pass under a call alone didn't name it"
        );
        fs::write(&marks[0], "").unwrap();
        assert_eq!(
            looks.held(),
            Some(Way::Mark(marks[0].clone())),
            "a pass under a mark and a call named the call"
        );
    }

    // A call gone on past the longest one holds anything keeps no pass
    // from starting, so a pass under way gives it no way either, though
    // its account's file still says it is on.
    #[test]
    fn a_pass_finds_no_hold_in_a_call_gone_on_past_what_a_call_holds() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        let file = account.join("calls-heard");
        fs::write(&file, "on\n").unwrap();
        let mut call = Call::default();
        call.look(&heard(dir.path(), SystemTime::now()), 0.0);
        let looks = Looks::new(&[], Some(dir.path()), call.clone(), LONGEST - 60.0);
        assert_eq!(
            looks.held(),
            Some(Way::Call(file.clone())),
            "a pass didn't find a call that still holds"
        );
        let looks = Looks::new(&[], Some(dir.path()), call, LONGEST + 60.0);
        assert_eq!(
            looks.held(),
            None,
            "a pass found a hold in a call gone on past what a call holds"
        );
    }

    // A pass that asks nobody of calls, as a guard told of no accounts'
    // folders does, finds none whatever a folder says.
    #[test]
    fn a_pass_told_of_no_accounts_folders_finds_no_call() {
        let dir = tempfile::tempdir().unwrap();
        let account = dir.path().join("1000");
        fs::create_dir(&account).unwrap();
        fs::write(account.join("calls-heard"), "on\n").unwrap();
        let looks = Looks::new(&[], None, Call::default(), 0.0);
        assert_eq!(
            looks.held(),
            None,
            "a pass found a call it was told to ask nobody of"
        );
    }
}
