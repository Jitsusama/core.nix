# pi's GitHub Door

The door a fenced pi command reaches GitHub through, holding the person's
token outside the fence and judging each call. `src/lib.rs` says how it
stands between, `src/judge.rs` which calls pass, and `tests/door.rs` runs
it whole against a stand-in for GitHub. `package.nix` builds it, and
`checks.nix` holds its checks, which pi's own checks.nix gathers.

`mutations.json` lists the GraphQL mutations it lets through, each by its
exact field name with the skill and the call that use it; a name not there
is refused. One name is there for a program's call rather than a command a
skill teaches, and this is what it gives the person:

- `markPullRequestReadyForReview`: a session's ask to merge a change it
  opened as a draft marks the draft ready itself, as `merge-net ready`
  does, so a merge takes one ask inside the fence as it does outside. The
  name lets a fenced command mark ready any pull request the token
  reaches, which merges nothing: a merge, and turning a pull request back
  into a draft, stay refused.
