//! Whether the mirror holds a commit, read from how git ends: a commit
//! it lacks is told from a git that ends some other way, which says
//! nothing of the commit and is said with git's own words.

use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::PathBuf;

use pi_packages::{environment, version};

use super::common::{Fixture, program};
use super::head;

/// A stand-in for git that says `words` on standard error and ends
/// `code`, whatever it is asked.
fn ending(fixture: &Fixture, code: i32, words: &str) -> PathBuf {
    let stand_in = fixture.config.root.join(format!("git-ending-{code}"));
    fs::create_dir_all(&fixture.config.root).expect("the root");
    fs::write(
        &stand_in,
        format!(
            "#!{}\necho '{words}' >&2\nexit {code}\n",
            program("sh").display()
        ),
    )
    .expect("a stand-in for git");
    fs::set_permissions(&stand_in, fs::Permissions::from_mode(0o755)).expect("one that runs");
    stand_in
}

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
        config.git = ending(&fixture, code, words);
        let env = environment::build_env(&config);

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
