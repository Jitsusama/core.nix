//! Cases over how the tick asks git for a day's landings: how many
//! times, what it hands git, and what it makes of an answer that lacks
//! a merge's files or a branch's time.

use super::*;

/// When a case's repository began, in seconds.
const BEGAN: i64 = 1_700_000_000;

/// A repository under `root` as core's clone is read, whose main took
/// `count` merges ten minutes apart, the first ten minutes after it
/// began: each of a branch whose one commit, made five minutes before
/// its merge, wrote a file named for it (`m0`, `m1` and on). Gives the
/// merges' names, oldest first.
fn core_of_merges(root: &Path, count: i64) -> (Core, Vec<String>) {
    let dated = |at: i64| format!("@{at} +0000");
    fs::create_dir_all(root).expect("the repository's folder");
    git_at(root, &dated(BEGAN), &["init", "-q", "-b", "main"]);
    let first = ["commit", "-q", "--allow-empty", "-m", "the first"];
    git_at(root, &dated(BEGAN), &first);
    let merges = (0..count)
        .map(|n| {
            let (file, merged) = (format!("m{n}"), BEGAN + 600 * (n + 1));
            let made = dated(merged - 300);
            git_at(root, &made, &["checkout", "-q", "-b", &file]);
            fs::write(root.join(&file), "one\n").expect("a file written");
            git_at(root, &made, &["add", &file]);
            git_at(root, &made, &["commit", "-q", "-m", &file]);
            git_at(root, &made, &["checkout", "-q", "main"]);
            let merge = ["merge", "-q", "--no-ff", "-m", "Merge pull request #7"];
            git_at(
                root,
                &dated(merged),
                &[&merge[..], &[file.as_str()]].concat(),
            );
            git_at(root, &made, &["rev-parse", "HEAD"])
        })
        .collect();
    let core = Core {
        dir: root.join(".git"),
    };
    (core, merges)
}

fn a_look(at: i64, core: &str) -> records::Look {
    records::Look {
        at,
        core: core.to_owned(),
        switched: true,
    }
}

// On 16 December main took 745 merges in a day, and each tick asked git
// three times and more of every one: for its branch's time, for its
// files, and of each look in turn whether its core held it. That was
// over 2,200 gits a tick and 14 to 18 s of processor, every five
// minutes, most of it some 1,500 walks of main's history.
#[test]
fn a_day_s_landings_ask_git_a_set_number_of_times_however_many_merges_it_holds() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (core, merges) = core_of_merges(root.path(), 6);
    let follower = records::Follower {
        looks: vec![
            a_look(BEGAN + 1250, &merges[1]),
            a_look(BEGAN + 2000, UNKNOWN),
            a_look(BEGAN + 3700, &merges[5]),
            a_look(BEGAN + 3800, &merges[5]),
        ],
        ..records::Follower::default()
    };
    let asked = Cell::new(0);
    let landings = landings_asked(
        |args| {
            asked.set(asked.get() + 1);
            core.git(args)
        },
        BEGAN,
        &follower,
    )
    .expect("the day's landings are read");
    assert_eq!(
        asked.get(),
        6,
        "git wasn't asked once for the merges, once for their files, once for their \
         branches' times and once for each of the three cores a look built, whatever \
         the six merges"
    );
    let read: Vec<_> = landings
        .iter()
        .map(|landing| {
            (
                landing.merge.sha.as_str(),
                landing.merge.at - BEGAN,
                landing.merge.last_commit.map(|at| at - BEGAN),
                landing.merge.files.join(" "),
                landing.on.as_ref().map(|look| look.at - BEGAN),
            )
        })
        .collect();
    let late = Some(3700);
    assert_eq!(
        read,
        [
            (merges[5].as_str(), 3600, Some(3300), "m5".to_owned(), late),
            (merges[4].as_str(), 3000, Some(2700), "m4".to_owned(), late),
            (merges[3].as_str(), 2400, Some(2100), "m3".to_owned(), late),
            (merges[2].as_str(), 1800, Some(1500), "m2".to_owned(), late),
            (
                merges[1].as_str(),
                1200,
                Some(900),
                "m1".to_owned(),
                Some(1250)
            ),
            (
                merges[0].as_str(),
                600,
                Some(300),
                "m0".to_owned(),
                Some(1250)
            ),
        ],
        "a merge's time, its branch's, its files or the first look whose core holds it \
         wasn't what a git for each had said"
    );
}

// A look's core is a word the follower's journal gave. Git's log takes
// one that opens with a dash as an option, and `--output=` names a file
// it writes.
#[test]
fn a_look_s_core_that_names_no_commit_is_never_handed_to_git() {
    let root = tempfile::tempdir().expect("a scratch folder");
    let (core, _) = core_of_merges(&root.path().join("core"), 1);
    let written = root.path().join("written");
    let follower = records::Follower {
        looks: vec![a_look(
            BEGAN + 700,
            &format!("--output={}", written.display()),
        )],
        ..records::Follower::default()
    };
    let landings =
        landings_asked(|args| core.git(args), BEGAN, &follower).expect("the landings are read");
    assert!(
        !written.exists(),
        "git was handed a look's core as an option, and wrote the file it names"
    );
    assert_eq!(
        landings.iter().map(|l| l.on.clone()).collect::<Vec<_>>(),
        [None],
        "a look whose core names no commit put a merge on"
    );
}

/// Git as a case has it answer: the merges' log names one merge, and
/// `files` and `times` answer the asks for what it changed and for when
/// its branch was last committed to.
fn git_saying(
    files: io::Result<&str>,
    times: io::Result<&str>,
) -> impl FnMut(&[&str]) -> io::Result<String> {
    let mut answers = [files, times].map(|said| said.map(str::to_owned));
    move |args: &[&str]| {
        if args.contains(&"--name-only") {
            std::mem::replace(&mut answers[0], Ok(String::new()))
        } else if args.contains(&"--no-walk=unsorted") {
            std::mem::replace(&mut answers[1], Ok(String::new()))
        } else {
            Ok("aa 1700 p1 b1 Merge pull request #7 from x/y\n".to_owned())
        }
    }
}

#[test]
fn the_day_s_landings_are_not_read_where_git_names_no_files_for_a_merge() {
    let follower = records::Follower::default();
    let read = landings_asked(
        git_saying(Ok("\0bb\n\nx.rs\n"), Ok("b1 1600\n")),
        0,
        &follower,
    );
    assert!(
        read.as_ref()
            .is_err_and(|why| why.to_string().contains("aa")),
        "a merge the log of files left out read as one that changed nothing: {read:?}"
    );
}

#[test]
fn a_merge_whose_branch_s_time_git_couldn_t_say_is_still_a_landing_with_none() {
    let follower = records::Follower::default();
    let times = Err(io::Error::other("bad object b1"));
    let landings = landings_asked(git_saying(Ok("\0aa\n\nx.rs\n"), times), 0, &follower)
        .expect("the landings are read");
    assert_eq!(
        landings
            .iter()
            .map(|l| (l.merge.last_commit, l.merge.files.join(" ")))
            .collect::<Vec<_>>(),
        [(None, "x.rs".to_owned())],
        "a merge wasn't a landing, with its files and no time for its branch"
    );
}
