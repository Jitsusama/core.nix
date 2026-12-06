use std::os::unix::process::ExitStatusExt;
use std::process::ExitStatus;

use super::*;

/// What a run of nix-store's that ended with `code`, having said these,
/// is read as.
fn read(code: i32, stdout: &str, stderr: &str) -> Result<BTreeSet<String>, String> {
    answered(Ok(Output {
        status: ExitStatus::from_raw(code << 8),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
    }))
}

#[test]
fn a_store_that_answered_names_the_paths_it_doesnt_hold() {
    assert_eq!(
        read(
            0,
            "/nix/store/a-x.drv\n/nix/store/b-y.drv\n",
            "warning: said beside\n"
        ),
        Ok(BTreeSet::from([
            "/nix/store/a-x.drv".to_owned(),
            "/nix/store/b-y.drv".to_owned()
        ])),
        "the paths the store said it doesn't hold weren't read"
    );
    assert_eq!(
        read(0, "", ""),
        Ok(BTreeSet::new()),
        "a store that holds every path asked of was read otherwise"
    );
}

// What nix-store 2.35.6 said on 6 December of a store it couldn't
// reach, and of a word it took for a flag. Neither is an answer about
// any path, and neither may begin a line of the log with "error:".
#[test]
fn a_nix_store_that_ended_badly_is_a_store_that_couldnt_be_asked_and_says_why() {
    assert_eq!(
        read(
            1,
            "",
            "error: cannot connect to socket at '/nonexistent/sock': No such file or directory\n"
        ),
        Err(
            "nix-store said: cannot connect to socket at '/nonexistent/sock': No such file or \
             directory"
                .to_owned()
        )
    );
    assert_eq!(
        read(
            1,
            "",
            "error: unknown flag '--foo'\nTry 'nix-store --help' for more information.\n"
        ),
        Err("nix-store said: unknown flag '--foo'".to_owned()),
        "the line that says why wasn't the one given"
    );
    // What it printed before it failed is no list of paths it doesn't hold.
    let silent = read(1, "/nix/store/a-x.drv\n", "");
    assert!(
        matches!(&silent, Err(why) if why.starts_with("nix-store ended")),
        "a nix-store that failed saying nothing was read as {silent:?}"
    );
}

// Where nix-store isn't on the path, or can't be run, nothing was asked.
#[test]
fn a_nix_store_that_never_ran_is_a_store_that_couldnt_be_asked() {
    let unrun = answered(Err(io::Error::new(
        io::ErrorKind::NotFound,
        "No such file or directory",
    )));
    assert_eq!(
        unrun,
        Err("nix-store couldn't be run: No such file or directory".to_owned())
    );
}

#[test]
fn only_a_word_written_as_a_stores_path_is_taken_for_a_derivations_file() {
    for path in [
        "/nix/store/xmqccj2ym364a8pqgdx8wxc6w2nmicc9-treefmt-check.drv",
        "/a/store_of/another+name/a?b=c-1.0.drv",
    ] {
        assert!(
            written_as_a_path(path),
            "{path} wasn't taken for a derivation's path"
        );
    }
    for word in [
        "--option",
        "-x.drv",
        "relative.drv",
        "./relative.drv",
        "/nix/store/xmqccj2ym364a8pqgdx8wxc6w2nmicc9-source",
        "/nix/store/a\nerror: planted.drv",
        "/nix/store/a b.drv",
        "/nix/store/a\u{1b}[2J.drv",
        "",
    ] {
        assert!(
            !written_as_a_path(word),
            "{word:?} was taken for a derivation's path"
        );
    }
}
