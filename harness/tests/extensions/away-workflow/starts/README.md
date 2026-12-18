# What a Start Learns of Itself

The away workflow's tests of what a session asks its node as it
starts, before all else, and what follows from the answer: that its
start has no person, so a reply that asks one is sent back with that
(`extensions/away-workflow/no-person.ts`), and that it was started
as a rehearsal, which its log says once before its first ask, the
session is told once, and each log entry of an ask then bears
(`extensions/away-workflow/rehearsal.ts`). `wiring.test.ts` loads
the workflow whole against a stand-in node, for the one line that
has it learn the word as it starts and for the notice a blocked
run raises on the desktop, which a rehearsal's never does. It
stands here because `../wiring.test.ts` is past the length a file
may grow at.
