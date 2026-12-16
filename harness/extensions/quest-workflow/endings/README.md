# Endings

What a close of a quest reads beside the verbs that seal one
(`../verbs/conclude.ts`, `../verbs/seal.ts`, `../verbs/sweep.ts`), where it
waits on the person's word (`../verbs/seal-asked.ts`).

- `held-by-id.ts`: a quest closed by id, from a session that doesn't
  have it loaded, is held for their word as a close by its own session
  is, and not closed where another session holds its row.
- `answered-in-log.ts`: on a session with no window, a line of theirs
  in its log answers the row that holds a close, where the session
  says so with `answered`.
- `put-down.ts`: a session that puts a quest down lowers the row it
  raised for its close, and keeps their answer where they left it open.
