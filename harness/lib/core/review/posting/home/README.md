# Written From Home

What the person's own machine writes for a machine a host refuses by
its address, as a cloud machine is by an owner that lists the
addresses its repositories answer: a review posted, a pull's branch
brought up from its base, and a branch of an open pull pushed. The
sign-in never crosses. What is to be written goes to the machine that
made this one, as data, and that machine judges it from what the host
says and writes it.

## Files

- **`acted.ts`**: how any of these acts is asked of the session's
  node, `mycelium act NAME --on HOME [--input] -- WORD`, asked again
  where that machine is busy, and what a session is told where
  nothing was made: the machine, the cause and a way on.
- **`asked.ts`**: the refused machine's side of a review. What it
  asks its node, the act `review-post` with the pull's page as its
  word and the draft on standard input, and what it says where
  nothing was posted. It asks again only where its node says a post
  is under way there for another, in the one sentence a node says of
  that; a refusal by the node that names any other reason ends at
  the first ask, and a later publish of the same draft asks once.
- **`asks-kept.ts`**: the record the refused machine keeps of each
  such ask, a line an ask with how it ended and the draft by its
  digest, so the asks of one review are counted and a draft the node
  refused for a reason is known at its next publish.
- **`wire.ts`**: the draft and the answer as they cross, each read
  whole or not at all, and how each program ends.
- **`judge.ts`**: the rule the person's machine judges a post by,
  from what the host says of the change and what that machine
  keeps, never from what the asker says of itself.
- **`node-said.ts`**: what the person bid or arranged at that
  machine's node, as it bears on such a post, asked once to judge
  and again as the post would leave.
- **`at-home.ts`**: what the program the review's act runs
  (`scripts/pi-review-at-home.ts`) does: its words, its read of the
  change, the gates each body passes, the one review it posts and
  the record it keeps, written before the post.
- **`update.ts`**: a pull's branch brought up from its base, the act
  `pull-update`. One judge, run by the machine that asks the host:
  the host says the pull is open and its author is the account
  signed in, or the host is asked for nothing. The program the act
  runs is `scripts/pi-pull-update-at-home.ts`.
- **`push.ts`**: the refused machine's side of a push, the act
  `branch-push`: the branch's page as its word, and on standard
  input one line (the head last read, the commit pushed, whether it
  replaces) and then a thin git bundle of what the host lacks.
- **`push-at-home.ts`**: what the program the push's act runs
  (`scripts/pi-branch-push-at-home.ts`) does. It pushes only to the
  head branch of the one open pull the account signed in wrote from
  that same repository, never to the default branch or to a pull the
  host says is set to merge itself or stands in a merge queue, and
  replaces what the host holds only where the host's head is the one
  the push named. A row that names repositories holds it to them. The
  bundle is unpacked in a folder of its own.

## The Record

What these acts wrote is kept in one folder, `for-machines/` in the
review state folder, which holds nothing else and is made by the
write that first needs it (`../posted.ts` says where):

- **`posted.jsonl`**: each review posted, its line written before the
  post.
- **`written.jsonl`**: each pass and each refusal of the two branch
  acts.

The machine that asks keeps a record of its own, `asked-home.jsonl`
in its review state folder: each ask it made for a review and how
that ask ended (`asks-kept.ts`), and no word of the draft.

The folder is their own so that a node running one of these programs
in a fence can let it write there and nowhere else. A node lets a
fenced act write whole folders, and the review state folder also
holds the councils' ledgers and the record a session's own post is
held by, which no act fed by another machine may write.
