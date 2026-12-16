# Artifact Ownership

Shared lifetime rules for stored tool results and captured web bundles.
Directories carry an atomic owner record. Dead plain-pi owners can be
reaped; hosted artifacts remain until the durable roster says the session
is unheld. Unknown ownership is preserved rather than guessed from age.

`closed.ts` is the other end: a host that closed a conversation for
good asks it to remove that conversation's folder from each root, by
its id alone, so neither waits for some session's next start.
