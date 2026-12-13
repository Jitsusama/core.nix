//! Whether the mirror holds a commit, read from how git ends: a commit
//! it lacks is told from a git that ends some other way, which says
//! nothing of the commit and is said with git's own words.

use std::path::PathBuf;

use pi_packages::{environment, version};

use super::common::Fixture;
use super::head;

/// A stand-in for git that says on standard error the words its
/// environment gives it and ends as that says, whatever it is asked;
/// told `STAND_IN_HOLDS`, it holds every commit it is asked of first.
const ENDING: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/follows/git-ending.sh");

#[test]
fn a_commit_the_mirror_lacks_reaches_nothing_and_is_no_error() {
    let fixture = Fixture::new();
    fixture.update();
    let at = head(&fixture);
    let lacking = "0123456789012345678901234567890123456789";
    let env = environment::build_env(&fixture.config);

    let weighed = version::reaches(&fixture.config, &fixture.place(), lacking, &at, &env);

    assert_eq!(
        weighed,
        Ok(false),
        "a commit the mirror lacks wasn't read as one that reaches nothing"
    );
}

#[test]
fn a_git_that_ends_neither_way_is_said_with_its_words_and_not_read_as_lacking() {
    // 127 is how a program that isn't there ends where it is started
    // all the same, and 128 how git ends at a mirror it can't read.
    for (code, words) in [
        (127, "git: not found"),
        (128, "fatal: not a git repository"),
    ] {
        let fixture = Fixture::new();
        fixture.update();
        let at = head(&fixture);
        let mut config = fixture.config.clone();
        config.git = PathBuf::from(ENDING);
        let mut env = environment::build_env(&config);
        env.push(("STAND_IN_WORDS".to_owned(), words.to_owned()));
        env.push(("STAND_IN_ENDS".to_owned(), code.to_string()));

        let weighed = version::reaches(&config, &fixture.place(), &at, &at, &env);

        assert!(
            weighed.as_ref().is_err_and(|why| {
                why.contains("could not say whether its mirror holds")
                    && why.contains(&format!("it ended {code}"))
                    && why.contains(words)
            }),
            "a git that ended {code} wasn't said with its end and its words: {weighed:?}"
        );
    }
}

#[test]
fn a_git_that_holds_both_and_cant_weigh_them_is_said_with_its_end_and_its_words() {
    let fixture = Fixture::new();
    fixture.update();
    let at = head(&fixture);
    let mut config = fixture.config.clone();
    config.git = PathBuf::from(ENDING);
    let mut env = environment::build_env(&config);
    env.push(("STAND_IN_HOLDS".to_owned(), "yes".to_owned()));
    env.push(("STAND_IN_WORDS".to_owned(), "fatal: bad object".to_owned()));
    env.push(("STAND_IN_ENDS".to_owned(), "128".to_owned()));

    let weighed = version::reaches(&config, &fixture.place(), &at, &at, &env);

    assert!(
        weighed.as_ref().is_err_and(|why| {
            why.contains("could not weigh")
                && why.contains("it ended 128")
                && why.contains("fatal: bad object")
        }),
        "a git that couldn't weigh two commits wasn't said with its end and its words: \
         {weighed:?}"
    );
}
