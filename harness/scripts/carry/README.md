# Carry

The carry program itself, `pi-carry.ts`, which says in its header what
each command line does. Nothing starts it by this path:
[`../pi-carry.ts`](../pi-carry.ts) is the entry a node, a launcher and
a room's bar name, and it runs this file once the stripped-source cache
is started, so a start reads back what an earlier one stripped of the
carry's TypeScript.

It lies in a folder of its own so it keeps the name `pi-carry.ts`, which
the guards on what a session's command starts know it by wherever it
lies (`lib/internal/pineapple/`), and so the entry keeps the path every
caller already names.
