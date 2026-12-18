# Cache

The model's prompt cache: what its prices make a compaction cost,
keeping an idle session's hour-long entry warm, for
`compaction-workflow` and the pi host's parked sessions, and keeping
the head of a running session's request as it was sent, and saying
before a lay what it costs each running session's cache.

## Files

- **`cache-prices.ts`**: the cache prices a compaction is weighed
  at, from the active model's own rates.
- **`cache-warming.ts`**: the rules for keeping an idle session's
  hour-long cache entry warm: when a warm falls due, which requests
  may be replayed, and when a warm missed its prefix.
- **`calls.ts`**: whether a call is on, asked through `calls/`, for
  work that would cut into one, such as a warm's upload, counting one
  it can't tell as none.
- **`head-hidden.ts`**: the declarations a session's requests leave
  out, kept in its log as its head first left them out, so a restart
  onto code that hides other names moves no tool the provider cached.
- **`head-leads.ts`**: a session's first system message kept at the
  head of each request, so a tool change is said in place and the
  cached prefix holds.
- **`kept-warm.ts`**: until when each session in this process keeps
  its own entry warm, as its warming says, which the idle clock reads
  so it ends no process whose cache nothing else would keep.
- **`neighbours.ts`**: which live sessions here warm their parked
  neighbours' caches, each saying so every look under its budget, so
  the idle clock parks a session whose carry another will warm on.
- **`lay-cost.ts`**: what a restart cost a running session's cache,
  read from the last request it sent before and the first after: each
  reason the provider writes again, in the sentence a writer reads.
- **`restart-probe.ts`**: those two requests, asked of pi itself: a
  session begun on one tree of the package and restarted on another,
  against a provider standing on this machine. `scripts/lay-cost.ts`
  runs both by name.
- **`retention.ts`**: the hour's retention a session asks for where
  its environment names none, which `compaction-workflow` sets as it
  loads.
- **`warming-carry.ts`**: an idle session's warming as kept on disk
  while no pi runs it, which a pi host or a live neighbour warms on
  while the session is parked, the warms sent for the session's
  next start to record, and the folder neighbours claim a warm in;
  and the same carry read from a file a move brought, for an arrival
  that lands the session parked (`warmingCarryIn`), with the one rule
  of which headers a carry may hold (`withoutCredentials`), for its
  writer and for that arrival.
- **`taken-carry.ts`**: a session's warming taken from the pi that
  holds it, asked on its bus by a carry that lands the session
  parked on another machine: taken, not copied, so one cache entry is
  never warmed from two machines, and given back where that carry
  fails. The taking says how a pi that shuts down first asks whether
  the carry took the warming along, and writes it where it didn't.
