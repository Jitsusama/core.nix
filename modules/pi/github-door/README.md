# pi's GitHub Door

The door a fenced pi command reaches GitHub through, holding the person's
token outside the fence and judging each call. `src/lib.rs` says how it
stands between, `src/judge.rs` which calls pass, and `tests/door.rs` runs
it whole against a stand-in for GitHub. `package.nix` builds it, and
`checks.nix` holds its checks, which the repository's checks.nix names.

`mutations.json` lists the GraphQL mutations it lets through, each by its
exact field name with the skill and the call that use it; a name not there
is refused. One name is there for a call a program makes on a skill's
behalf, where the others are commands a skill teaches as typed: the review
skill's merge asks `merge-net ready`, which runs `gh pr ready`. This is
what it gives the person, and what it costs:

- `markPullRequestReadyForReview`: a session's ask to merge a change it
  opened as a draft marks the draft ready itself, so a merge takes one ask
  inside the fence as it does outside. The name lets a fenced command mark
  ready any pull request the token reaches. That merges nothing, since a
  merge stays refused, but a draft is a hold other tools read, and the
  fence can't put one back: turning a pull request into a draft stays
  refused too, and the journal names the call, not the pull request.
