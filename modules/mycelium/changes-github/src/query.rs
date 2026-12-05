//! The one query a reading sends GitHub for a few units.

use std::fmt::Write as _;

use serde_json::Value;

use crate::asked::{Asked, Repository};

/// How many units one query asks after, so each stays well inside what
/// GitHub lets one query cost and answers in a few seconds.
pub const PER_QUERY: usize = 10;

/// How many open changes are read of a repository: the ones updated last,
/// since those are the ones in play.
pub const CHANGES: usize = 50;

/// How many of a change's checks and of its review threads are read. A
/// change with more of either says less of them (change.rs).
pub const EACH: usize = 100;

/// The query asking after each of `asked`, each under an alias of its
/// own, `u0` on, so the answer says which is which.
pub fn query(asked: &[Asked]) -> String {
    let aliases = asked
        .iter()
        .enumerate()
        .fold(String::new(), |mut all, (at, one)| {
            let (Asked::Open(repository) | Asked::Change(repository, _)) = one;
            let Repository { owner, name } = repository;
            let (owner, name) = (quoted(owner), quoted(name));
            let holds = match one {
                Asked::Open(_) => format!(
                    "pullRequests(states: OPEN, first: {CHANGES}, \
                 orderBy: {{field: UPDATED_AT, direction: DESC}}) {{ nodes {{ ...change }} }}"
                ),
                Asked::Change(_, number) => {
                    format!("pullRequest(number: {number}) {{ ...change }}")
                }
            };
            // Writing to a string can't fail.
            let _ = writeln!(
                all,
                "  u{at}: repository(owner: {owner}, name: {name}) {{ {holds} }}"
            );
            all
        });
    format!(
        r"query {{
{aliases}}}
fragment change on PullRequest {{
  number state isDraft headRefOid updatedAt reviewDecision mergeable
  totalCommentsCount
  reviewRequests {{ totalCount }}
  mergeQueueEntry {{ state }}
  reviewThreads(first: {EACH}) {{ totalCount nodes {{ isResolved }} }}
  commits(last: 1) {{ nodes {{ commit {{ statusCheckRollup {{ state
    contexts(first: {EACH}) {{ totalCount nodes {{ __typename
      ... on CheckRun {{ name status conclusion }}
      ... on StatusContext {{ context state }} }} }} }} }} }} }}
}}
"
    )
}

/// A string as GraphQL writes one, which JSON's quoting is.
fn quoted(text: &str) -> String {
    Value::String(text.to_owned()).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_query_asks_each_unit_under_its_own_alias_and_only_reads() {
        let tern = Repository {
            owner: "jsama".to_owned(),
            name: "tern".to_owned(),
        };
        let asked = [Asked::Open(tern.clone()), Asked::Change(tern, 12)];
        let query = query(&asked);
        assert_eq!(query, include_str!("../tests/asked.txt"));
        assert_eq!(
            repos::github::reads_only(&query),
            Ok(()),
            "repos sends GitHub nothing else"
        );
    }
}
