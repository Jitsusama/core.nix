//! Handing an ask to main's own merge-net. `ready` hears only the
//! merge-net origin's main builds (`built.rs`), and one that was older
//! refused and told its writer to build main's, ask `needs` with it and
//! ask again. Since writers merge their own changes that refusal came
//! whenever merge-net itself had just moved on main: on 7 December, in
//! one hour, four asks over three changes were refused or made twice for
//! it, each a build by hand and a second ask minutes after the first.
//!
//! So an older merge-net now does those steps itself: it builds main's
//! with nix, asks it `needs` where the commit asked of is the one
//! checked out, and hands it the ask, ending as it ends. What main's
//! prints of `ready` is the answer, and its last line is still the one
//! line a caller keeps. The merge-net handed to is told so
//! ([`HANDED`]), and where it finds itself older too, as when main moved
//! again while it was built, it refuses as before rather than build a
//! third: one ask builds at most once. Where nix can't build it, the
//! refusal is the old one, with why.

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use super::built::FOLDER;
use super::merged::{STOPPED, stopped_within};
use crate::git;
use crate::state::short;

/// Set for the merge-net an ask is handed to.
pub const HANDED: &str = "MERGE_NET_HANDED";

/// How long main's merge-net may take to build, in seconds. It took 105
/// at its longest on 7 December, beside three gates, and 3 where the
/// store already held it.
const WITHIN: &str = "900";

/// What nix is given to build the merge-net `main` holds from the
/// repository at `root`, for this machine, and print where it is.
fn build_args(root: &str, main: &str) -> Vec<String> {
    let expression = format!(
        "let f = builtins.getFlake \"git+file://{root}?rev={main}\"; in \
         f.inputs.nixpkgs.legacyPackages.${{builtins.currentSystem}}.callPackage \
         (f.outPath + \"/{FOLDER}package.nix\") {{ }}"
    );
    [
        "build",
        "--impure",
        "--no-link",
        "--print-out-paths",
        "--expr",
    ]
    .map(str::to_owned)
    .into_iter()
    .chain([expression])
    .collect()
}

/// The merge-net nix built, by the path it `printed` last, or why none
/// is there.
fn program(printed: &str) -> Result<PathBuf, String> {
    let path = printed
        .lines()
        .map(str::trim)
        .rfind(|line| line.starts_with('/'))
        .ok_or_else(|| "nix built it and printed no path".to_owned())?;
    let program = Path::new(path).join("bin/merge-net");
    if program.is_file() {
        Ok(program)
    } else {
        Err(format!("nix built no program at {}", program.display()))
    }
}

/// Build the merge-net `main` holds with `nix`, which says what it does
/// as it goes, and give its program.
fn built(nix: &mut Command, root: &str, main: &str) -> Result<PathBuf, String> {
    let ran = nix
        .args(build_args(root, main))
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output()
        .map_err(|error| format!("nix couldn't be run: {error}"))?;
    match ran.status.code() {
        Some(0) => program(&String::from_utf8_lossy(&ran.stdout)),
        Some(code) if STOPPED.contains(&code) => {
            Err(format!("nix was stopped, not done within {WITHIN} seconds"))
        }
        _ => Err(format!("nix ended with {}", ran.status)),
    }
}

/// What an ask is handed on by.
pub struct Hand<'a> {
    /// Whether this merge-net was itself handed the ask.
    pub handed: bool,
    /// Whether the commit asked of is the one checked out, which is the
    /// one `needs` speaks of.
    pub checked_out: bool,
    /// Builds main's merge-net and gives its program.
    pub build: &'a dyn Fn() -> Result<PathBuf, String>,
    /// The command that runs a program.
    pub run: &'a dyn Fn(&Path) -> Command,
    /// Says a line to whoever asked.
    pub say: &'a dyn Fn(&str),
}

/// Ask main's merge-net `needs`, saying each line it answers, since the
/// one line a caller of `ready` keeps is `ready`'s own. One that can't
/// answer is said, and `ready` is asked all the same: its refusal names
/// what is owed.
fn needs(program: &Path, hand: &Hand) {
    let asked = (hand.run)(program)
        .arg("needs")
        .stdin(Stdio::null())
        .stderr(Stdio::inherit())
        .output();
    match asked {
        Ok(ran) => {
            for line in String::from_utf8_lossy(&ran.stdout).lines() {
                (hand.say)(&format!("main's merge-net needs: {line}"));
            }
            if !ran.status.success() {
                (hand.say)(&format!(
                    "main's merge-net couldn't say what this head needs ({}), so its ready \
                     speaks by what was heard before",
                    ran.status
                ));
            }
        }
        Err(error) => (hand.say)(&format!(
            "main's merge-net couldn't be asked needs: {error}"
        )),
    }
}

/// Hand the ask of `commit` to the merge-net `main` builds, this one
/// being older, and give how it ended: 1 with the `refusal` where this
/// one was handed the ask itself or main's can't be built.
pub fn handed(commit: &str, main: &str, refusal: &str, hand: &Hand) -> u8 {
    if hand.handed {
        (hand.say)(refusal);
        return 1;
    }
    (hand.say)(&format!(
        "this merge-net isn't the one origin's main ({}) builds, so main's is built and \
         asked in its place",
        short(main)
    ));
    let program = match (hand.build)() {
        Ok(program) => program,
        Err(why) => {
            (hand.say)(&format!("main's merge-net wasn't built here: {why}"));
            (hand.say)(refusal);
            return 1;
        }
    };
    if hand.checked_out {
        needs(&program, hand);
    } else {
        (hand.say)(&format!(
            "{} isn't the commit checked out, which is the one needs speaks of, so needs \
             isn't asked again",
            short(commit)
        ));
    }
    let ended = (hand.run)(&program)
        .args(["ready", commit])
        .env(HANDED, "1")
        .status();
    match ended {
        // An end no exit code says, as by a signal, is no yes.
        Ok(status) => status
            .code()
            .and_then(|code| u8::try_from(code).ok())
            .unwrap_or(1),
        Err(error) => {
            (hand.say)(&format!("main's merge-net couldn't be run: {error}"));
            (hand.say)(refusal);
            1
        }
    }
}

/// [`handed`], of the ask of `commit` made where `ready` was asked,
/// refused by this merge-net with `refusal`.
pub fn on(commit: &str, main: &str, refusal: &str) -> ExitCode {
    let build = || {
        let root = git(&["rev-parse", "--show-toplevel"])?;
        built(&mut stopped_within(WITHIN), &root, main)
    };
    let hand = Hand {
        handed: std::env::var_os(HANDED).is_some(),
        checked_out: git(&["rev-parse", "HEAD"]).is_ok_and(|head| head == commit),
        build: &build,
        run: &|program| Command::new(program),
        say: &|line| eprintln!("merge-net: {line}"),
    };
    ExitCode::from(handed(commit, main, refusal, &hand))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;
    use std::fs;

    use super::*;
    use crate::ready::merged::tests::stand_in;

    const REFUSAL: &str = "this merge-net isn't the one origin's main builds; build main's";

    /// A folder of `name`'s own holding a merge-net that keeps what it
    /// is asked and whether it was told the ask was handed, answers
    /// `needs` with a line and as `needs` says, and ends `ready` as
    /// `ready` says. It is read by sh rather than run itself, so no
    /// test writing a program of its own can leave it busy as it starts.
    fn mains(name: &str, needs: u8, ready: u8) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("merge-net-handed-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(folder.join("bin")).expect("the stand-in's folder");
        let at = folder.display();
        let script = format!(
            "printf '%s|%s\\n' \"$*\" \"${{{HANDED}-untold}}\" >> '{at}/asked'\n\
             case \"$1\" in\n\
             needs) echo vm-one; exit {needs} ;;\n\
             *) exit {ready} ;;\n\
             esac\n"
        );
        fs::write(folder.join("bin/merge-net"), script).expect("the stand-in");
        folder
    }

    /// What the stand-in in `folder` was asked, a line each.
    fn asked(folder: &Path) -> Vec<String> {
        // One never asked kept nothing, which reads as no lines.
        let kept = fs::read_to_string(folder.join("asked")).unwrap_or_default();
        kept.lines().map(str::to_owned).collect()
    }

    /// Hand an ask of `abc` on by the stand-in in `folder`, as a
    /// merge-net `handed` the ask or not, at a commit `checked_out` or
    /// not, and give how it ended with what was said.
    fn hand_on(folder: &Path, handed_here: bool, checked_out: bool) -> (u8, Vec<String>) {
        let said = RefCell::new(Vec::new());
        let hand = Hand {
            handed: handed_here,
            checked_out,
            build: &|| Ok(folder.join("bin/merge-net")),
            run: &|program| {
                let mut sh = Command::new("sh");
                sh.arg(program);
                sh
            },
            say: &|line| said.borrow_mut().push(line.to_owned()),
        };
        let ended = handed("abc", "0123456789abcdef", REFUSAL, &hand);
        (ended, said.into_inner())
    }

    #[test]
    fn an_older_merge_net_asks_mains_needs_then_ready_and_ends_as_it_ends() {
        for (ready, name) in [(0, "yes"), (1, "no"), (64, "wrongly")] {
            let folder = mains(name, 0, ready);
            let (ended, said) = hand_on(&folder, false, true);
            assert_eq!(ended, ready, "the ask didn't end as main's did: {said:?}");
            assert_eq!(
                asked(&folder),
                ["needs|untold", "ready abc|1"],
                "main's wasn't asked needs and then ready of the commit, told it was handed"
            );
            assert!(
                said.iter()
                    .any(|line| line.contains("main's is built and asked")),
                "nothing says the ask was handed on: {said:?}"
            );
            assert!(
                said.iter()
                    .any(|line| line == "main's merge-net needs: vm-one"),
                "what needs answered isn't said, or went where ready's one line goes: {said:?}"
            );
            assert!(
                !said.iter().any(|line| line == REFUSAL),
                "an ask handed on was refused too: {said:?}"
            );
            let _ = fs::remove_dir_all(&folder);
        }
    }

    #[test]
    fn needs_is_asked_only_of_the_commit_checked_out_and_its_failure_still_asks_ready() {
        let folder = mains("elsewhere", 0, 0);
        let (ended, said) = hand_on(&folder, false, false);
        assert_eq!(ended, 0, "the ask didn't end as main's did: {said:?}");
        assert_eq!(
            asked(&folder),
            ["ready abc|1"],
            "needs was asked of a commit that isn't checked out"
        );
        assert!(
            said.iter()
                .any(|line| line.contains("isn't the commit checked out")),
            "nothing says why needs wasn't asked: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);

        let folder = mains("needs-fails", 3, 1);
        let (ended, said) = hand_on(&folder, false, true);
        assert_eq!(ended, 1, "ready's own end isn't the ask's: {said:?}");
        assert_eq!(
            asked(&folder),
            ["needs|untold", "ready abc|1"],
            "a needs that failed kept ready from being asked"
        );
        assert!(
            said.iter()
                .any(|line| line.contains("couldn't say what this head needs")),
            "a needs that failed isn't said: {said:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_merge_net_handed_the_ask_refuses_rather_than_build_again() {
        let folder = mains("again", 0, 0);
        let (ended, said) = hand_on(&folder, true, true);
        assert_eq!(
            (ended, said),
            (1, vec![REFUSAL.to_owned()]),
            "one handed the ask didn't refuse as an older one did before"
        );
        assert_eq!(
            asked(&folder),
            Vec::<String>::new(),
            "one handed the ask handed it on again"
        );
        let _ = fs::remove_dir_all(&folder);
    }

    #[test]
    fn a_merge_net_that_cant_be_built_or_run_refuses_with_why() {
        let said = RefCell::new(Vec::new());
        let unbuilt = Hand {
            handed: false,
            checked_out: true,
            build: &|| Err("nix ended with exit status: 1".to_owned()),
            run: &|_| panic!("nothing was built to run"),
            say: &|line| said.borrow_mut().push(line.to_owned()),
        };
        assert_eq!(
            handed("abc", "0123456789abcdef", REFUSAL, &unbuilt),
            1,
            "a build that failed didn't end the ask as a refusal"
        );
        let lines = said.take();
        assert_eq!(
            lines[1..],
            [
                "main's merge-net wasn't built here: nix ended with exit status: 1",
                REFUSAL
            ],
            "a build that failed doesn't say why and then refuse as before: {lines:?}"
        );
        let gone = Hand {
            build: &|| Ok(PathBuf::from("/nowhere/bin/merge-net")),
            run: &|program| Command::new(program),
            ..unbuilt
        };
        assert_eq!(
            handed("abc", "0123456789abcdef", REFUSAL, &gone),
            1,
            "a program that can't be run didn't end the ask as a refusal"
        );
        let lines = said.take();
        assert!(
            lines.iter().any(|line| line.contains("couldn't be run"))
                && lines.last().map(String::as_str) == Some(REFUSAL),
            "a program that can't be run doesn't say so and refuse as before: {lines:?}"
        );
    }

    #[test]
    fn nix_builds_mains_package_for_this_machine_and_its_program_is_found() {
        let args = build_args("/repo", "0123456789abcdef");
        assert_eq!(
            args[..5],
            [
                "build",
                "--impure",
                "--no-link",
                "--print-out-paths",
                "--expr"
            ],
            "nix isn't asked to build and print the path, leaving no link in the tree"
        );
        for part in [
            "git+file:///repo?rev=0123456789abcdef",
            "/tools/merge-net/package.nix",
            "${builtins.currentSystem}",
        ] {
            assert!(
                args[5].contains(part),
                "the build lacks {part:?}: {}",
                args[5]
            );
        }
        let folder = mains("built", 0, 0);
        let printed = format!("/nix/store/another\n{}\n", folder.display());
        let nix = |script: &str| built(&mut stand_in(script), "/repo", "0123456789abcdef");
        assert_eq!(
            nix(&format!("printf '%s' '{printed}'")),
            Ok(folder.join("bin/merge-net")),
            "the program isn't the one in the last path nix printed"
        );
        assert_eq!(
            nix("echo /nowhere"),
            Err("nix built no program at /nowhere/bin/merge-net".to_owned()),
            "a path holding no merge-net was taken as built"
        );
        assert_eq!(
            nix("exit 0"),
            Err("nix built it and printed no path".to_owned()),
            "a nix that printed nothing was taken as built"
        );
        assert_eq!(
            nix("echo /nowhere; exit 124"),
            Err(format!("nix was stopped, not done within {WITHIN} seconds")),
            "a build stopped at its limit isn't said as that"
        );
        let failed = nix(&format!("echo '{}'; exit 1", folder.display()));
        assert!(
            failed
                .as_ref()
                .is_err_and(|why| why.starts_with("nix ended with")),
            "a nix that failed was taken as built: {failed:?}"
        );
        let _ = fs::remove_dir_all(&folder);
    }
}
