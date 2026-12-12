# pi's GitHub Door

The door a fenced pi command reaches GitHub through, holding the person's
token outside the fence and judging each call. `src/lib.rs` says how it
stands between, `src/judge.rs` which calls pass, and `tests/door.rs` runs
it whole against a stand-in for GitHub. `package.nix` builds it, and
`checks.nix` holds its checks, which the repository's checks.nix names.

`mutations.json` lists the GraphQL mutations it lets through, each by its
exact field name with the skill and the call that use it; a name not there
is refused. For most the skill shows the call, typed or in a script of its
own. One name is there for a call no skill shows, made by a program outside
the skill that picks the pull request itself: the review skill's merge asks
`merge-net ready`, which runs `gh pr ready` on the draft at the commit asked
of. This is what it gives the person, and what it costs:

- `markPullRequestReadyForReview`: a session's ask to merge a change it
  opened as a draft marks the draft ready itself, so a merge takes one ask
  inside the fence as it does outside. The name lets a fenced command mark
  ready any pull request the token reaches, and one call may mark several.
  The door merges nothing, since a merge stays refused, but a draft is a
  hold other tools read, and one of them merges: lock-follows lands its own
  pull request, unattended, once that is no draft and its checks pass, so a
  fenced command that marks one ready lifts the stop a person put on it.
  The fence can't put a draft back, since turning a pull request into one
  stays refused too, and the journal names the call, the session and the
  time, not the pull request. Which one it was is on GitHub, where the
  pull request's timeline shows the mark at that time, and
  `gh pr ready --undo` outside the fence makes it a draft again.

One REST write is let through for a program outside any skill too: the
commit status `merge-net ready` writes its answer as. A POST to a
repository's `statuses/SHA` passes where its body says the context
`merge-net/ready`, a state of success or failure and at most a description,
each once; another name, another state, a link or a doubled key is refused,
as is every other write under `statuses`. This is what it gives the person,
and what it costs:

- With it a head asked about from inside the fence carries ready's yes at
  GitHub as one asked about outside does, so a rule on main asking for that
  status doesn't refuse every merge a fenced session makes, and a later no
  can be written over the yes.
- The door judges the call's words, not who sends it: a fenced command can
  write a yes on any commit of any repository the token reaches with no ask
  of `ready`, as any login that may push can outside the fence. The journal
  names the call, the session and the time; the commit's statuses at GitHub
  name the login and the minute, and a status of the same name written
  after it takes its place.
