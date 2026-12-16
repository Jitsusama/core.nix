//! How the link a node was told its sessions' harness stands at
//! stood as the node started, and the one line that says it: a look
//! held to a bound, so a place that never answers costs a node's
//! start that bound and no more.

use std::path::{Path, PathBuf};
use std::time::Duration;

/// How long a node that starts waits for the look at the link it was
/// told: a second, where a disk that answers does so in far less.
pub(super) const WITHIN: Duration = Duration::from_secs(1);

/// How the place a node was told its link stands at stood as the
/// node looked, once.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Stood {
    /// A link there, whose target was reached or was not for another
    /// reason than that nothing stands there: why such a link isn't
    /// read is a measure's to say, at a measure's pace.
    Link,
    /// A link there whose way ends at nothing that stands, with its
    /// first hop as the link says it: the way may lead on through
    /// other links, and the look says of none of them where it
    /// ends.
    LeadsNowhere(PathBuf),
    /// What is no link.
    NoLink,
    /// Nothing.
    Nothing,
    /// A place the node is let look at by nothing, with the system's
    /// own words of that.
    ShutOut(String),
    /// A place it can't look at for any other reason, with the
    /// system's own words of it.
    Unseen(String),
    /// A place that gave the look no answer in this long.
    Unanswered(Duration),
    /// A look that ended with no answer, or that no thread could be
    /// begun for: nothing was waited for. Which of the two is not
    /// kept, so the line says either.
    Unmade,
}

impl Stood {
    /// How `link` stands now, by one reading of the link and one
    /// look through it to where its way ends. What stands there and
    /// is no link is read as a link by nothing, which is the one
    /// thing the system says by an invalid input of a path no flag
    /// and no unit can put a NUL in. A link pointed anew between
    /// the reading and the look is said by the hop first read.
    pub(super) fn at(link: &Path) -> Self {
        use std::io::ErrorKind;
        match link.read_link() {
            Ok(leads) => {
                let found = link.metadata();
                if found.is_err_and(|error| error.kind() == ErrorKind::NotFound) {
                    Self::LeadsNowhere(leads)
                } else {
                    Self::Link
                }
            }
            Err(error) => match error.kind() {
                ErrorKind::InvalidInput => Self::NoLink,
                ErrorKind::NotFound => Self::Nothing,
                ErrorKind::PermissionDenied => Self::ShutOut(error.to_string()),
                _ => Self::Unseen(error.to_string()),
            },
        }
    }

    /// What `look` makes of `link`, or that the place gave no answer
    /// where the look isn't done within `within`. The look is made
    /// on a thread of its own, which a place that never answers
    /// holds for as long, and whoever asks is held `within` and no
    /// more. A look that ends with no answer, as where no thread
    /// can be begun, is said as that, never as a wait.
    pub(super) fn within(
        link: &Path,
        within: Duration,
        look: impl FnOnce(&Path) -> Self + Send + 'static,
    ) -> Self {
        use std::sync::mpsc::RecvTimeoutError;
        let (answers, answer) = std::sync::mpsc::channel();
        let asked = link.to_owned();
        let looking = move || drop(answers.send(look(&asked)));
        drop(std::thread::Builder::new().spawn(looking));
        match answer.recv_timeout(within) {
            Ok(stood) => stood,
            Err(RecvTimeoutError::Timeout) => Self::Unanswered(within),
            Err(RecvTimeoutError::Disconnected) => Self::Unmade,
        }
    }

    /// The line that says it of `link`, which the node of `machine`
    /// was told by a flag or by `variable` in its unit: what the
    /// node was told, and where no link to something stands there
    /// what does, why, what follows and what its keeper can do. A
    /// link's first hop is the word of whoever may write the link,
    /// as long as a path may be and, escaped, up to six times
    /// that: it is said inside quotes with each quote of either
    /// kind, backslash and control in it escaped, so no name can
    /// pass for the node's own words after it.
    pub(super) fn said(&self, machine: &str, link: &Path, variable: &str) -> String {
        let told = format!(
            "mycelium: {machine}'s node is told {} as the link its sessions' harness stands at",
            link.display()
        );
        let another = format!("by --harness-link or {variable} in its unit");
        let nothing = format!("so {machine} says nothing of what its sessions start under");
        match self {
            Self::Link => told,
            Self::LeadsNowhere(leads) => format!(
                "{told}, and the link leads by \"{}\" to nothing that stands, {nothing} \
                 until it does; lay the build where that way ends, point the link at the \
                 harness's build, or tell the node another {another}",
                leads.display().to_string().escape_debug()
            ),
            Self::NoLink => format!(
                "{told}, and what stands there is no link, {nothing} while it stands; tell \
                 the node the link that leads to the harness's build, {another}"
            ),
            Self::Nothing => format!(
                "{told}, and no link stands there, {nothing} until one does; lay the link, \
                 or tell the node another {another}"
            ),
            Self::ShutOut(error) => format!(
                "{told}, which it can't look at: {error}, {nothing} until it can; let the \
                 node, as its unit runs it, reach the folders above the link, or tell the \
                 node another {another}"
            ),
            Self::Unseen(error) => format!(
                "{told}, which it can't look at: {error}, {nothing} until it can; mend the \
                 way to the link, or tell the node another {another}"
            ),
            Self::Unanswered(within) => format!(
                "{told}, and the place gave its look no answer within {} s, so the node \
                 starts without saying how the link stands; see that the disk the link \
                 lies on answers, or tell the node another {another}",
                within.as_secs()
            ),
            Self::Unmade => format!(
                "{told}, and its look at the place was not begun or ended with no answer, so \
                 the node starts without saying how the link stands, which its measures read \
                 all the same; start the node again to have it said, or tell the node another \
                 {another}"
            ),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::symlink;
    use std::sync::mpsc;

    use super::*;

    /// How long a case waits for a thread of its own to end.
    const PATIENCE: Duration = Duration::from_secs(30);

    /// What every line opens with, of a link at `/h/current` told
    /// the node of tern.
    const TOLD: &str = "mycelium: tern's node is told /h/current as the link its sessions' \
                        harness stands at";

    /// What every line that names a way ends with.
    const ANOTHER: &str = "by --harness-link or MYCELIUM_HARNESS_LINK in its unit";

    /// What a line says follows, before until when.
    const NOTHING: &str = "so tern says nothing of what its sessions start under";

    // Each way a told link can stand is said in a line of its own,
    // whole: what the node was told, what stands there, what follows
    // and what its keeper can do. No account and no system changes a
    // word of any of them, so each is held here and not by a node
    // run as an account that may be let look anywhere. The wait a
    // node's own look is held to is said as the one second the
    // page and the row of it say.
    #[test]
    fn each_way_a_told_link_stood_is_said_whole_in_a_line_of_its_own() {
        let said = |stood: &Stood| {
            let link = Path::new("/h/current");
            stood.said("tern", link, "MYCELIUM_HARNESS_LINK")
        };
        let denied = "Permission denied (os error 13)".to_owned();
        let no_folder = "Not a directory (os error 20)".to_owned();
        let rows = [
            (Stood::Link, TOLD.to_owned()),
            (
                Stood::LeadsNowhere(PathBuf::from("versions/9")),
                format!(
                    "{TOLD}, and the link leads by \"versions/9\" to nothing that stands, \
                     {NOTHING} until it does; lay the build where that way ends, point the \
                     link at the harness's build, or tell the node another {ANOTHER}"
                ),
            ),
            (
                Stood::LeadsNowhere(PathBuf::from("a \"b\"\\c\nmycelium: tern's node")),
                format!(
                    "{TOLD}, and the link leads by \"a \\\"b\\\"\\\\c\\nmycelium: tern\\'s node\" \
                     to nothing that stands, {NOTHING} until it does; lay the build where \
                     that way ends, point the link at the harness's build, or tell the node \
                     another {ANOTHER}"
                ),
            ),
            (
                Stood::NoLink,
                format!(
                    "{TOLD}, and what stands there is no link, {NOTHING} while it stands; \
                     tell the node the link that leads to the harness's build, {ANOTHER}"
                ),
            ),
            (
                Stood::Nothing,
                format!(
                    "{TOLD}, and no link stands there, {NOTHING} until one does; lay the \
                     link, or tell the node another {ANOTHER}"
                ),
            ),
            (
                Stood::ShutOut(denied),
                format!(
                    "{TOLD}, which it can't look at: Permission denied (os error 13), \
                     {NOTHING} until it can; let the node, as its unit runs it, reach the \
                     folders above the link, or tell the node another {ANOTHER}"
                ),
            ),
            (
                Stood::Unseen(no_folder),
                format!(
                    "{TOLD}, which it can't look at: Not a directory (os error 20), {NOTHING} \
                     until it can; mend the way to the link, or tell the node another \
                     {ANOTHER}"
                ),
            ),
            (
                Stood::Unanswered(WITHIN),
                format!(
                    "{TOLD}, and the place gave its look no answer within 1 s, so the node \
                     starts without saying how the link stands; see that the disk the link \
                     lies on answers, or tell the node another {ANOTHER}"
                ),
            ),
            (
                Stood::Unmade,
                format!(
                    "{TOLD}, and its look at the place was not begun or ended with no answer, \
                     so the node starts without saying how the link stands, which its \
                     measures read all the same; start the node again to have it said, or \
                     tell the node another {ANOTHER}"
                ),
            ),
        ];
        for (stood, line) in rows {
            assert_eq!(said(&stood), line, "the line of {stood:?}");
        }
    }

    // One look tells the ways a place can stand apart: nothing
    // there, a folder or a plain file, a link to a build by a bare
    // name beside it, a link to nothing with its first hop as the
    // link says it, be the nothing at that hop or at the end of a
    // second link, a link whose target lies under a plain file or
    // is itself, which is a link all the same, and a name under a
    // plain file, which can't be looked at.
    #[test]
    fn a_look_tells_each_way_a_place_stands_apart() {
        let home = tempfile::tempdir().expect("a folder");
        let home = home.path();
        std::fs::create_dir(home.join("build")).expect("a build laid");
        std::fs::write(home.join("plain"), "plain").expect("a plain file");
        let linked = |name: &str, to: &str| {
            let link = home.join(name);
            symlink(to, &link).expect("a link laid");
            link
        };
        let rows = [
            (home.join("absent"), Stood::Nothing),
            (home.join("build"), Stood::NoLink),
            (home.join("plain"), Stood::NoLink),
            (linked("to-a-build", "build"), Stood::Link),
            (
                linked("to-nothing", "versions/9"),
                Stood::LeadsNowhere(PathBuf::from("versions/9")),
            ),
            (
                linked("by-a-second", "to-nothing"),
                Stood::LeadsNowhere(PathBuf::from("to-nothing")),
            ),
            (linked("under-a-file", "plain/build"), Stood::Link),
            (linked("to-itself", "to-itself"), Stood::Link),
        ];
        for (place, stood) in rows {
            assert_eq!(Stood::at(&place), stood, "how {} stands", place.display());
        }
        let under = Stood::at(&home.join("plain/current"));
        assert!(
            matches!(under, Stood::Unseen(_)),
            "a name under a plain file can't be looked at: {under:?}"
        );
    }

    // A place that never answers holds whoever asks the bound it
    // was handed and no more: the answer is that none came, with the
    // bound, while the look is out still on a thread of its own, and
    // the look ends once the place answers, its answer kept by
    // nobody. A held look that half a minute frees of nothing gives
    // up, so a wait with no bound, or a look made on the asker's own
    // thread, fails this case and hangs no run.
    #[test]
    fn a_place_that_never_answers_holds_a_start_its_bound_and_no_more() {
        let (answer, answers) = mpsc::channel::<()>();
        let (ended, ends) = mpsc::channel();
        let bound = Duration::from_millis(20);
        let asker = std::thread::current().id();
        let held = move |_: &Path| {
            let apart = std::thread::current().id() != asker;
            let released = answers.recv_timeout(PATIENCE).is_ok();
            let _ = ended.send(apart && released);
            Stood::Link
        };
        let stood = Stood::within(Path::new("/h/current"), bound, held);
        assert_eq!(
            stood,
            Stood::Unanswered(bound),
            "no answer came while the look was held"
        );
        assert_eq!(
            ends.try_recv(),
            Err(mpsc::TryRecvError::Empty),
            "and the look is out still"
        );
        answer.send(()).expect("the look is there to release");
        assert_eq!(
            ends.recv_timeout(PATIENCE),
            Ok(true),
            "the look, on a thread of its own, ends once its place answers"
        );
    }

    // A look done in time is what the look found, and one that was
    // made and ends with no answer is said as that, never as a place
    // that was waited for.
    #[test]
    fn a_look_done_in_time_is_what_it_found_and_one_that_ends_with_none_is_no_answer() {
        let found = Stood::within(Path::new("/h/current"), PATIENCE, |_| Stood::NoLink);
        assert_eq!(found, Stood::NoLink, "what the look found");
        let (ended, ends) = mpsc::channel::<()>();
        let gone = move |_: &Path| -> Stood {
            let _ = ended.send(());
            std::panic::resume_unwind(Box::new("a look that ends with no answer"))
        };
        let stood = Stood::within(Path::new("/h/current"), PATIENCE, gone);
        assert_eq!(stood, Stood::Unmade, "a look that ended with none");
        assert_eq!(ends.recv_timeout(PATIENCE), Ok(()), "and the look was made");
    }
}
