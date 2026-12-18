# The Fences Seen, in Parts

What `../fences.rs` keeps apart from itself:

- `asked.rs`: a session's fence lowered as the node's socket is
  asked for it. Only the person's own login or an agent shown
  unfenced asks it, of a session that stands nowhere here; only the
  agent fence is lowered, and never one a hypha's own needs asked
  for; and every other ask is refused in words that open with the
  machine's name and end on what works.
- `lowered.rs`: what a lowering does to what was seen. The lowering
  is kept first, in `fences-lowered.json` beside what was seen, the
  newest 1024; then the session is kept as seen in none, which tells
  one lowered from one never seen. The strict fence is never
  lowered, and a later look raises a lowered session as it raises
  any.
