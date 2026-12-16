# Cache

The model's prompt cache: what its prices make a compaction cost,
keeping an idle session's hour-long entry warm, for
`compaction-workflow` and the pi host's parked sessions, and keeping
the head of a running session's request as it was sent.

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
- **`retention.ts`**: the hour's retention a session asks for where
  its environment names none, which `compaction-workflow` sets as it
  loads.
- **`warming-carry.ts`**: an idle session's warming as kept on disk
  while no pi runs it, which a pi host warms on while the session is
  parked, and the warms it sent for the session's next start to record.
