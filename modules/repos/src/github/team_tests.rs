//! The teams a change asks review of: asked in the one query each
//! refresh sends, held as GitHub spells each team's organisation and
//! slug, and never kept.

use super::tests::{answer, one};
use super::*;

#[test]
fn the_one_query_asks_each_review_requests_team_by_its_organisation_and_slug() {
    let text = query(&[one("Jitsusama/core.nix")]);
    assert_eq!(
        text.matches("... on Team { slug organization { login } }")
            .count(),
        1,
        "the shared query doesn't ask a team reviewer's organisation and slug once:\n{text}"
    );
}

#[test]
fn a_change_holds_the_teams_its_review_asks_apart_from_the_people() {
    let mut node = answer()["data"]["r0"]["pullRequests"]["nodes"][0].clone();
    node["reviewRequests"] = serde_json::json!({"nodes": [
        {"requestedReviewer": {"login": "jsama"}},
        {"requestedReviewer": {"slug": "infra", "organization": {"login": "Kestrel-Co"}}},
        {"requestedReviewer": {"slug": "no-organisation"}},
        {"requestedReviewer": {"organization": {"login": "kestrel-co"}}},
        {"requestedReviewer": null},
        {"requestedReviewer": {"slug": "tools", "organization": {"login": "osprey"}}},
    ]});
    let read = change(&node).expect("the change reads");
    assert_eq!(
        read.review_asked_of,
        ["jsama"],
        "a team was read as a person whose review is asked"
    );
    assert_eq!(
        read.review_asked_through,
        ["Kestrel-Co/infra", "osprey/tools"],
        "the teams asked weren't each read as organisation/slug, or a part team was"
    );
}

#[test]
fn the_teams_a_change_asks_are_never_kept() {
    let mut node = answer()["data"]["r0"]["pullRequests"]["nodes"][0].clone();
    node["reviewRequests"] = serde_json::json!({"nodes": [
        {"requestedReviewer": {"slug": "infra", "organization": {"login": "Kestrel-Co"}}},
    ]});
    let read = change(&node).expect("the change reads");
    let written = serde_json::to_string(&read).expect("it writes");
    assert!(
        !written.contains("infra"),
        "a team whose review was asked was kept: {written}"
    );
}

#[test]
fn a_team_github_wont_name_leaves_its_repository_read_and_the_team_unsaid() {
    // The App's token may be refused a team's organisation or slug, and
    // GitHub then answers the rest with that field null.
    let mut answer = answer();
    answer["data"]["r0"]["pullRequests"]["nodes"][0]["reviewRequests"] = serde_json::json!({"nodes": [
        {"requestedReviewer": {"slug": "infra", "organization": null}},
    ]});
    answer["errors"]
        .as_array_mut()
        .expect("the answer's errors")
        .push(serde_json::json!({
            "type": "FORBIDDEN",
            "path": ["r0", "pullRequests", "nodes", 0, "reviewRequests", "nodes", 0,
                     "requestedReviewer", "organization"],
            "message": "Resource not accessible by integration"
        }));
    let asked = [one("Jitsusama/core.nix")];
    let (changes, unread) = parse(&answer, &asked, Through::App);
    let read = changes
        .get("github:Jitsusama/core.nix")
        .expect("a repository lost its changes to one team GitHub wouldn't name");
    assert!(
        !unread
            .iter()
            .any(|why| why.starts_with("github:Jitsusama/core.nix")),
        "a repository was said unread for one team: {unread:?}"
    );
    assert!(
        read[0].review_asked_through.is_empty(),
        "a team GitHub wouldn't name whole was held: {:?}",
        read[0].review_asked_through
    );
}
