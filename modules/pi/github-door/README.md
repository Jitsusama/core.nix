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
repository's `statuses/SHA` passes where the commit is named by its forty
hex digits and its body says the context `merge-net/ready`, a state of
success or failure and at most a description, each once. Another name,
another state, a link, a doubled key, a query, or a body holding `&` or `=`
is refused, as is every other write under `statuses`. This is what it gives
the person, and what it costs:

- With it a head asked about from inside the fence carries ready's yes at
  GitHub as one asked about outside does, so a rule on main asking for that
  status doesn't refuse every merge a fenced session makes, and a later no
  can be written over the yes.
- The door judges the call's words, not who sends it. A fenced command can
  write a yes on any commit of any repository the token reaches with no ask
  of `ready`, and a no over a yes `ready` did say, as any login that may
  push can outside the fence.
- A yes written so lands nothing alone: the door refuses every merge, and
  the tools that merge ask `ready` again first. Once a rule on main asks for
  the status, though, it is all GitHub itself holds a merge on, so whatever
  merges with no ask of `ready`, a person's button or an auto-merge switched
  on outside the fence, goes through on it. A no written so stops another
  seat's merge under that rule until `ready` is asked again and says yes.
- A status can't be deleted, only written over. Asking `merge-net ready` of
  the head again writes what it answers; outside the fence a person takes a
  yes back with `gh api repos/OWNER/REPO/statuses/SHA -f state=failure
  -f context=merge-net/ready`. GitHub takes a thousand statuses for one
  commit and name and refuses the next, and the door's own cap is past that
  in an hour, so a command that writes in a loop can leave a commit no
  status can be written over. Nothing here counts this write apart.
- The journal names the session, the time, the repository and the commit,
  since they are the call's path. It holds no body, so it doesn't say
  whether a yes or a no was written; the commit's statuses at GitHub say
  that, with the login and the minute.
