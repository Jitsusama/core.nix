//! Whether main's host stopped an ask by its rate limit rather than by
//! refusing the account's token. GitHub answers 403 for both, so the code
//! alone can't tell them apart; only the limit's headers on the answer
//! can, and curl writes them out beside the code for each failed answer.

use crate::read::ASKING_THE_HOST;
use crate::run::Failure;

/// What curl writes of each failed answer: its address and code, and on a
/// second line its rate-limit headers, each empty where the host sent
/// none. The first line's " answered NNN" ending is what the reads of a
/// 404 and a refused token match, so it stays as it is.
pub const FAILED_ANSWER: &str = "%{onerror}%{url} answered %{http_code}\n%{url} rate limit \
                                 remaining=%header{x-ratelimit-remaining} \
                                 retry-after=%header{retry-after}\n";

/// The words that open the second line, after the answer's address.
const RATE_LIMIT: &str = " rate limit ";

/// Whether a failed ask of main's host was stopped by its rate limit, by
/// curl's line for the failed answer's limit headers: none of the limit
/// left, or a wait the host asks for before the next ask. A failure of a
/// step before the ask, such as the token command, says nothing of it.
pub fn rate_limited(failure: &Failure) -> bool {
    failure.why.starts_with(ASKING_THE_HOST)
        && failure.lines.iter().any(|line| {
            let Some((_, said)) = line.split_once(RATE_LIMIT) else {
                return false;
            };
            said.split_whitespace().any(|field| {
                field == "remaining=0"
                    || field
                        .strip_prefix("retry-after=")
                        .is_some_and(|wait| !wait.is_empty())
            })
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::read::unknown_to_host;

    /// A failed ask of main's host answered `code`, with `limit` as its
    /// rate-limit headers, as curl writes it out.
    fn answered(code: &str, limit: &str) -> Failure {
        Failure {
            why: format!("{ASKING_THE_HOST} failed (exit status: 22)"),
            lines: vec![
                format!("https://api.example/repos/kestrel/core answered {code}"),
                format!("https://api.example/repos/kestrel/core rate limit {limit}"),
            ],
        }
    }

    #[test]
    fn a_403_with_the_host_s_limit_spent_is_a_rate_limit() {
        for limit in ["remaining=0 retry-after=", "remaining= retry-after=60"] {
            assert!(
                rate_limited(&answered("403", limit)),
                "a 403 with {limit} wasn't read as a rate limit"
            );
        }
    }

    #[test]
    fn a_403_with_the_limit_unspent_is_no_rate_limit() {
        for limit in ["remaining=4999 retry-after=", "remaining= retry-after="] {
            assert!(
                !rate_limited(&answered("403", limit)),
                "a 403 with {limit} was read as a rate limit, not a refused token"
            );
        }
    }

    #[test]
    fn the_limit_s_line_hides_no_404_and_no_step_before_the_ask() {
        assert!(
            unknown_to_host(&answered("404", "remaining=4999 retry-after=")),
            "the limit's line hid a 404 from the host"
        );
        let token = Failure {
            why: "asking for a token failed (exit status: 1)".into(),
            lines: vec!["x rate limit remaining=0 retry-after=".into()],
        };
        assert!(
            !rate_limited(&token),
            "a token command's words were read as the host's limit"
        );
    }
}
