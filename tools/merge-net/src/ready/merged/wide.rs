//! A build of more checks than one nix is given, case by case: how it
//! is cut, what each nix is allowed of the build's one limit, and
//! which part it fails as.

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::AtomicU64;

use super::tests::{lacking, stand_in};
use super::*;

/// A file of this process's own for a stand-in to write, not there yet.
fn kept(name: &str) -> PathBuf {
    let kept = std::env::temp_dir().join(format!("merge-net-wide-{name}-{}", std::process::id()));
    let _ = fs::remove_file(&kept);
    kept
}

/// As many checks as `count`, named by their place.
fn named(count: usize) -> Vec<String> {
    (0..count).map(|n| format!("check-{n}")).collect()
}

/// A nix that runs `script`, told first how many seconds it has.
fn told(script: &str) -> impl Fn(u64) -> Command + Sync + '_ {
    move |seconds| {
        let mut nix = stand_in(script);
        nix.arg(seconds.to_string());
        nix
    }
}

/// A failure that ended as `ended`, saying `said`.
fn unbuilt(said: &str, ended: Ended) -> Unbuilt {
    Unbuilt {
        said: said.to_owned(),
        ended,
    }
}

#[test]
fn a_wide_build_goes_to_a_nix_for_each_part_within_what_is_left_of_one_limit() {
    // 7 December: 387 checks named by a change to the terminal kit
    // weren't built in the fifteen minutes six are given. 8 December:
    // one nix took 21 minutes to evaluate them.
    let kept = kept("parts");
    let script = format!(
        "echo \"$1 $(($# - 3))\" >> {}; case \"$*\" in *linux.gone*) echo \"{}\" >&2; exit 1;; \
         esac",
        kept.display(),
        lacking("gone")
    );
    // The merge lacks the first, so the rest of its part are built
    // again, one fewer.
    let checks = named(386);
    let mut checks: Vec<&str> = checks.iter().map(String::as_str).collect();
    checks.insert(0, "gone");
    let built = built_in(&told(&script), ("/a", "abc"), &checks, 3, &|| 83, None);
    // A stand-in that wrote nothing is read as one given nothing.
    let given = fs::read_to_string(&kept).unwrap_or_default();
    let _ = fs::remove_file(&kept);
    let mut given: Vec<&str> = given.lines().collect();
    given.sort_unstable();
    let mut wanted = vec!["3517 24"; 16];
    wanted.insert(0, "3517 23");
    wanted.push("3517 3");
    assert_eq!(
        (built, given),
        (Ok(()), wanted),
        "387 checks, 83 seconds into their build, weren't built 24 to a nix, each nix \
         allowed what is left of the hour their count is allowed, and only the part \
         that held a check the merge lacks built again"
    );
}

#[test]
fn a_part_begun_once_the_builds_time_is_spent_runs_no_nix() {
    let kept = kept("spent");
    let script = format!("echo \"$1\" >> {}; exit 124", kept.display());
    let checks = named(parts::EACH + 1);
    let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
    let nearly = built_in(&told(&script), ("/a", "abc"), &checks, 0, &|| 899, None);
    let spent = built_in(&told(&script), ("/a", "abc"), &checks, 0, &|| 900, None);
    // A stand-in that wrote nothing is read as one given nothing.
    let given = fs::read_to_string(&kept).unwrap_or_default();
    let _ = fs::remove_file(&kept);
    assert_eq!(
        (given.as_str(), nearly, spent),
        (
            "1\n",
            Err(unbuilt(
                "stopped, not done within 900 seconds, saying:\n",
                Ended::Stopped
            )),
            Err(unbuilt(
                "stopped, not begun within the 900 seconds the build had",
                Ended::Stopped
            ))
        ),
        "a part begun a second before its build's limit wasn't given that second, a \
         stop didn't name the build's limit, or a part begun at the limit ran a nix \
         with none"
    );
}

#[test]
fn each_nix_has_what_is_left_of_the_builds_limit_when_it_begins() {
    let kept = kept("left");
    let script = format!(
        "echo \"$1\" >> {}; case \"$*\" in *linux.gone*) echo \"{}\" >&2; exit 1;; esac",
        kept.display(),
        lacking("gone")
    );
    // The merge lacks the first, so its part is built twice.
    let checks = named(parts::EACH * 2);
    let mut checks: Vec<&str> = checks.iter().map(String::as_str).collect();
    checks.insert(0, "gone");
    // Each look at the clock finds it 200 seconds on, one as a nix
    // begins and one as a part passes, and the parts are built one
    // after another.
    let clock = AtomicU64::new(0);
    let spent = || clock.fetch_add(200, Ordering::Relaxed);
    let built = built_in(&told(&script), ("/a", "abc"), &checks, 0, &spent, None);
    // A stand-in that wrote nothing is read as one given nothing.
    let given = fs::read_to_string(&kept).unwrap_or_default();
    let _ = fs::remove_file(&kept);
    assert_eq!(
        (built, given.as_str()),
        (Ok(()), "1470\n1270\n870\n470\n"),
        "four nix, one of them its part's second, begun 200 seconds apart and 200 more \
         after a part passed, weren't each allowed what was left of their build's 1470 \
         seconds then"
    );
}

#[test]
fn each_nix_of_a_build_in_parts_is_told_its_share_of_the_machines_builds() {
    let kept = kept("share");
    let script = format!(
        "case \"$*\" in *\" --max-jobs 1 --cores 5\") echo shared;; \
         *--max-jobs*|*--cores*) echo other;; *) echo unsaid;; esac >> {}",
        kept.display()
    );
    let wide = named(parts::EACH * 2 + 1);
    let wide: Vec<&str> = wide.iter().map(String::as_str).collect();
    let at = ("/a", "abc");
    // Three nix at once on a machine set to two builds of eight cores.
    let built = [
        built_in(&told(&script), at, &wide, 8, &|| 0, Some((2, 8))),
        // One nix builds as the machine is set to, and so does each
        // where nix didn't say how that is.
        built_in(
            &told(&script),
            at,
            &wide[..parts::EACH],
            8,
            &|| 0,
            Some((2, 8)),
        ),
        built_in(&told(&script), at, &wide, 8, &|| 0, None),
    ];
    // A stand-in that wrote nothing is read as one given nothing.
    let given = fs::read_to_string(&kept).unwrap_or_default();
    let _ = fs::remove_file(&kept);
    let mut given: Vec<&str> = given.lines().collect();
    given.sort_unstable();
    assert_eq!(
        (built, given),
        (
            [Ok(()), Ok(()), Ok(())],
            vec![
                "shared", "shared", "shared", "unsaid", "unsaid", "unsaid", "unsaid"
            ]
        ),
        "three nix at once weren't each told one build of five cores, their share of \
         two builds of eight, or one nix alone was told a share"
    );
    let set = [
        settings_in("allowed-users = *\ncores = 16\nmax-jobs = 32\nmax-silent-time = 0\n"),
        settings_in("cores = 16\nmax-jobs = auto\n"),
        settings_in("max-jobs = 32\n"),
        settings_in("cores = 0\nmax-jobs = 2\n").map(|(jobs, cores)| (jobs, cores.min(1))),
    ];
    assert_eq!(
        set,
        [Some((32, 16)), None, None, Some((2, 1))],
        "what nix says it is set to build isn't read, words that say no number were, \
         or no cores set wasn't read as the machine's"
    );
}

#[test]
fn a_wide_build_fails_as_the_part_whose_builder_failed_over_one_stopped_before_it() {
    // The first part waits for the second to fail, through 6000
    // turns of a hundredth of a second, so a minute at the least, and
    // is stopped then: earlier in the checks, and saying nothing of
    // them.
    let mark = kept("mark");
    let script = format!(
        "case \"$*\" in *\"linux.check-0 \"*) n=0; while [ ! -e {mark} ] && [ $n -lt 6000 ]; \
         do sleep 0.01; n=$((n + 1)); done; echo waited >&2; exit 124;; \
         *\"linux.check-24 \"*) printf \"error: Cannot build '/nix/store/a.drv'.\\n  \
         Reason: builder failed with exit code 1.\\n  > a check's own words\\n\" >&2; \
         : > {mark}; exit 1;; esac",
        mark = mark.display()
    );
    let checks = named(parts::EACH * 2 + 1);
    let checks: Vec<&str> = checks.iter().map(String::as_str).collect();
    let failed = built_in(&told(&script), ("/a", "abc"), &checks, 3, &|| 0, None)
        .expect_err("a build with two parts failed passed");
    let _ = fs::remove_file(&mark);
    assert!(
        matches!(failed.ended, Ended::Builder(_)) && failed.said.contains("a check's own words"),
        "a build with a part stopped and a later part's builder failed didn't fail as \
         the one that names a check, or its parts weren't built at once: {failed:?}"
    );
}

#[test]
fn a_build_fails_as_the_part_that_says_most_of_the_checks() {
    let stopped = || unbuilt("stopped", Ended::Stopped);
    let said = [
        most_said(vec![
            stopped(),
            unbuilt("itself", Ended::Itself),
            unbuilt("a builder", Ended::Builder(7)),
            unbuilt("a later builder", Ended::Builder(8)),
        ]),
        most_said(vec![
            unbuilt("killed", Ended::Killed),
            unbuilt("itself", Ended::Itself),
            unbuilt("a later itself", Ended::Itself),
            unbuilt("unrun", Ended::Unrun),
        ]),
        most_said(vec![
            unbuilt("unrun", Ended::Unrun),
            stopped(),
            unbuilt("killed", Ended::Killed),
        ]),
        most_said(Vec::new()),
    ]
    .map(|most| most.map(|unbuilt| unbuilt.said));
    assert_eq!(
        said,
        [
            Some("a builder".to_owned()),
            Some("itself".to_owned()),
            Some("unrun".to_owned()),
            None
        ],
        "a build's failure isn't its first part where a builder failed, then the first \
         that ended by itself, then the first"
    );
}
