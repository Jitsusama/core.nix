# Posting Tests

The tests of who may post a review in the person's name, which
`../../../../extensions/review-integration/posting.ts` decides, and
of the acts `typed.ts` beside it hears a typed line for.

- `posts-in-his-name.test.ts`: the list of changes that are the
  person's own, and what a refusal says.
- `posts-for-the-person-behind.test.ts`: a session the person is
  behind, by a line of theirs in its log or its node's word of its
  start, and one nobody is behind.
- `asks-its-node-once.test.ts`: one decision asks the session's
  node once, a post not let go says whether its node said nobody
  asked, was not asked or has not said, and a start still going is
  called again rather than refused.
- `posts-across-a-stack.test.ts`: a review of a stack, change by
  change.
- `says-each-post.test.ts`: every post said as a landing, one a
  change a session, counted on at each.
- `no-loose-comment.test.ts`: a top-level comment on a change the
  person did not write is refused with the review named as the way,
  while an answer in a thread and a comment on their own change go.
- `no-shell-post.test.ts`: a `gh pr comment` or `gh pr review`
  typed as a bash command is refused before it runs on a change not
  known to be the person's own, with the review tools named as the
  way, while one on their own change and the merge's command run;
  and so a comment said as an issue's, a close's or a reopening's
  comment and any edit, while a comment on an issue that is no
  pull request runs.
