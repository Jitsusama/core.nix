# Artifact Ownership

Shared lifetime rules for stored tool results and captured web bundles.
Directories carry an atomic owner record. Dead plain-pi owners can be
reaped; hosted artifacts remain until the durable roster says the session
is unheld. Unknown ownership is preserved rather than guessed from age.

`closed.ts` is the other end: a host that closed a conversation for
good asks it to move that conversation's folder, by its id alone, out
of each root into the root's `.closed`, where every roster reads and
none holds the conversation, and then to remove everything in there,
so neither waits for some session's next start to reap it.
