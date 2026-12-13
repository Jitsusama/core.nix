//! A package that follows a ref and is turned to another repository,
//! or between a whole one and a folder of one: what the ref names
//! there is taken, and until it names something the version the
//! package has stays as it is, never made again from the repository it
//! left.

use std::fs;
use std::time::SystemTime;

use pi_packages::config::{Config, Package};
use pi_packages::run::{self, Done};

use super::common::{Fixture, git};
use super::{INSIDE, Larger, moved_to, place, settings, update};

/// The ref a package follows, in whichever repository it is of.
const JUDGED: &str = "refs/judged/main";

/// Install the fixture's package whole, at what [`JUDGED`] names: the
/// commit installed, and the settings that installed it.
fn followed_whole(fixture: &Fixture) -> (String, Config) {
    git(&fixture.upstream, &["update-ref", JUDGED, "HEAD"]);
    let whole = fixture.config.packages[0].clone().following(JUDGED);
    let before = settings(fixture, whole.expect("a ref to follow"));
    let left = moved_to(&update(&before)).to_owned();
    (left, before)
}

/// `package` in the place `before`'s package has, following [`JUDGED`]
/// of its own repository.
fn turned_to(before: &Config, package: Package) -> Config {
    let key = before.packages[0].key.to_string_lossy().into_owned();
    let turned = package
        .kept_at(&key)
        .and_then(|package| package.following(JUDGED))
        .expect("a package");
    let mut after = before.clone();
    after.packages[0] = turned;
    after
}

/// One more update of `config`'s package: what it did, and whether
/// `current` still leads to the folder it led to. A version made again
/// goes by the same commit in a folder of another name.
fn updated(config: &Config) -> (Result<Done, String>, bool) {
    let current = place(config).current();
    let before = fs::read_link(&current).expect("a version installed");
    let done = run::update_one(config, &config.packages[0], SystemTime::now(), None)
        .map(|outcome| outcome.done);
    (done, fs::read_link(&current).ok() == Some(before))
}

/// What an update leaves a package as that stays at `left`, its ref
/// naming nothing yet.
fn stays(left: String) -> Done {
    Done::Stays {
        commit: left,
        names: None,
    }
}

#[test]
fn a_follower_turned_to_a_repository_without_its_history_takes_what_the_ref_names() {
    // What is installed is a commit of the repository it left, which
    // the one it turned to never held, so no step back can be told of
    // it: what the ref names there is the next version.
    let fixture = Fixture::new();
    let (left, before) = followed_whole(&fixture);
    let larger = Larger::copying(&fixture);
    let judged = larger.head();
    git(&larger.dir, &["update-ref", JUDGED, &judged]);
    larger.change_inside("not yet judged");
    let after = turned_to(&before, larger.package());

    let taken = run::update_one(&after, &after.packages[0], SystemTime::now(), None);

    assert_eq!(
        taken.map(|outcome| (outcome.done, outcome.crossed)),
        Ok((
            Done::Moved {
                from: Some(left),
                to: judged
            },
            true
        )),
        "a follower turned to a repository without its history took no version there, \
         or didn't say it crossed"
    );
    assert!(
        place(&after).current().join("extension.ts").is_file(),
        "the version it turned to holds no extension at its top"
    );
}

#[test]
fn a_follower_turned_where_its_ref_names_nothing_yet_keeps_what_it_has() {
    // The version it has is the repository's it left, which can't be
    // laid as a folder of the one it turned to.
    let fixture = Fixture::new();
    let (left, before) = followed_whole(&fixture);
    let larger = Larger::copying(&fixture);
    let after = turned_to(&before, larger.package());

    let (kept, as_it_was) = updated(&after);

    assert_eq!(
        kept,
        Ok(stays(left)),
        "a follower turned where its ref names nothing didn't stay as it was"
    );
    assert!(as_it_was, "what it had installed was made again");
}

#[test]
fn a_follower_turned_is_not_made_again_from_a_like_named_folder_of_what_it_left() {
    // The repository it left holds a folder of the name its settings
    // now say, which is no folder of the repository they say.
    let fixture = Fixture::new();
    let own = fixture.upstream.join(INSIDE);
    fs::create_dir_all(&own).expect("a folder of its own");
    fs::write(own.join("note.txt"), "its own\n").expect("a file in it");
    fixture.commit("a folder of the same name");
    let (left, before) = followed_whole(&fixture);
    let larger = Larger::copying(&fixture);
    let after = turned_to(&before, larger.package());

    let (kept, as_it_was) = updated(&after);

    assert_eq!(
        kept,
        Ok(stays(left)),
        "a like-named folder of the repository it left was taken for its own"
    );
    assert!(as_it_was, "it was made again from the repository it left");
}

#[test]
fn a_folder_that_followed_and_is_turned_to_a_whole_repository_keeps_what_it_has() {
    // Turned the other way: the commit it has is the larger
    // repository's, which the package's own never held.
    let fixture = Fixture::new();
    let larger = Larger::copying(&fixture);
    git(&larger.dir, &["update-ref", JUDGED, "HEAD"]);
    let folder = larger.package().following(JUDGED);
    let before = settings(&fixture, folder.expect("a ref to follow"));
    let left = moved_to(&update(&before)).to_owned();
    let after = turned_to(&before, fixture.config.packages[0].clone());

    let (kept, as_it_was) = updated(&after);

    assert_eq!(
        kept,
        Ok(stays(left)),
        "a folder turned to a whole repository didn't stay as it was"
    );
    assert!(as_it_was, "it was made again from the repository it left");
}

#[test]
fn a_follower_turned_whose_links_lead_outside_the_root_keeps_what_it_has_too() {
    // Its version would be built again for its links, and can't be: no
    // commit of the repository it turned to is named yet.
    let fixture = Fixture::new();
    let (left, before) = followed_whole(&fixture);
    let larger = Larger::copying(&fixture);
    let mut after = turned_to(&before, larger.package());
    let store = after.root.join(".pnpm-store");
    let store = store.to_string_lossy().into_owned();
    after
        .env
        .push(("npm_config_store_dir".to_owned(), store.clone()));
    after.env.push(("pnpm_config_store_dir".to_owned(), store));

    let (kept, as_it_was) = updated(&after);

    assert_eq!(
        kept,
        Ok(stays(left)),
        "a turned follower linked outside the root didn't stay as it was"
    );
    assert!(as_it_was, "what it had installed was made again");
}

#[test]
fn a_follower_turned_to_a_folder_that_is_a_file_at_its_commit_keeps_what_it_has() {
    let fixture = Fixture::new();
    let (left, before) = followed_whole(&fixture);
    git(&fixture.upstream, &["update-ref", "-d", JUDGED]);
    let file = before.packages[0].clone().of_folder("package.json");
    let after = turned_to(&before, file.expect("a folder's name"));

    let (kept, as_it_was) = updated(&after);

    assert_eq!(
        kept,
        Ok(stays(left)),
        "a file of the folder's name was taken for the folder"
    );
    assert!(as_it_was, "what it had installed was made again");
}
