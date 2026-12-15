//! A change asking the review of a team the machine declares, as GitHub
//! spells a team's organisation and slug: counted and named as one asking
//! the login, while a team the machine doesn't declare counts for nobody.

use super::*;

/// The teams the work realm's machine declares, as home.nix gives them:
/// one well spelled, one in another case than GitHub's, and words that
/// are no team.
const TEAMS: &str = "kestrel-co/infra,Osprey/Tools, ,no-slug,/no-org,kestrel-co/a b";

/// `change`, asking the review of `teams` alone.
fn through(teams: &[&str], change: Change) -> Change {
    Change {
        review_asked_of: Vec::new(),
        review_asked_through: teams.iter().copied().map(str::to_owned).collect(),
        ..change
    }
}

/// What mycelium is told of `seen` by the work realm's receptor
/// declaring `teams`, word for word.
fn said_with(teams: Option<&str>, seen: &Seen) -> Vec<String> {
    receptor("/nix/store/x-mycelium/bin/mycelium")
        .with_teams(teams.map(Into::into))
        .arguments(seen, NOW, 4242)
        .into_iter()
        .map(|word| word.into_string().expect("words of unicode"))
        .collect()
}

/// The word after `flag` in `words`.
fn after<'a>(words: &'a [String], flag: &str) -> Option<&'a str> {
    let at = words.iter().position(|word| word == flag)?;
    words.get(at + 1).map(String::as_str)
}

/// The items `words` names, in order.
fn items(words: &[String]) -> Vec<&str> {
    words
        .windows(2)
        .filter(|pair| pair[0] == "--item")
        .map(|pair| pair[1].as_str())
        .collect()
}

#[test]
fn a_change_asking_a_declared_team_is_counted_and_named_as_one_asking_the_login() {
    let asked = numbered(
        "kestrel-co/tool",
        12,
        through(&["Kestrel-Co/INFRA"], change("asked", NOW - 60, &[])),
    );
    let seen = seen(&[("github:kestrel-co/tool", vec![asked])], &[]);
    let words = said_with(Some(TEAMS), &seen);
    assert_eq!(
        after(&words, "--addressed"),
        Some("1"),
        "a change asking a declared team, GitHub's case aside, wasn't counted: {words:?}"
    );
    assert_eq!(
        items(&words),
        ["kestrel-co/tool#12@osprey"],
        "a change asking a declared team wasn't named: {words:?}"
    );
}

#[test]
fn a_team_the_machine_doesnt_declare_counts_for_nobody() {
    let asked = numbered(
        "kestrel-co/tool",
        12,
        through(&["kestrel-co/payments"], change("asked", NOW - 60, &[])),
    );
    let seen = seen(&[("github:kestrel-co/tool", vec![asked])], &[]);
    for teams in [Some(TEAMS), None] {
        let words = said_with(teams, &seen);
        assert_eq!(
            after(&words, "--addressed"),
            Some("0"),
            "a team declared as {teams:?} counted another team's ask: {words:?}"
        );
        assert!(
            items(&words).is_empty(),
            "a team declared as {teams:?} named another team's ask: {words:?}"
        );
    }
}

#[test]
fn words_that_name_no_team_whole_declare_none() {
    let asked = |number, team: &str| {
        numbered(
            "kestrel-co/tool",
            number,
            through(&[team], change("asked", NOW - 60, &[])),
        )
    };
    let seen = seen(
        &[(
            "github:kestrel-co/tool",
            vec![
                asked(1, "no-slug"),
                asked(2, "/no-org"),
                asked(3, "kestrel-co/a b"),
                asked(4, "osprey/tools"),
            ],
        )],
        &[],
    );
    let words = said_with(Some(TEAMS), &seen);
    assert_eq!(
        items(&words),
        ["kestrel-co/tool#4@osprey"],
        "a word naming no organisation and slug whole was taken for a team: {words:?}"
    );
}

#[test]
fn a_change_asking_both_the_login_and_a_declared_team_is_counted_and_named_once() {
    let mut asked = numbered("kestrel-co/tool", 12, change("asked", NOW - 60, &["jsama"]));
    asked.review_asked_through = vec!["kestrel-co/infra".to_owned()];
    let seen = seen(&[("github:kestrel-co/tool", vec![asked])], &[]);
    let words = said_with(Some(TEAMS), &seen);
    assert_eq!(
        after(&words, "--addressed"),
        Some("1"),
        "a change asking the login and a team was counted twice: {words:?}"
    );
    assert_eq!(
        items(&words),
        ["kestrel-co/tool#12@osprey"],
        "a change asking the login and a team wasn't named once: {words:?}"
    );
}
