# An Ask That Stands

The away workflow's tests of what leaves an ask of a session's on its
person's list, and what does not.

A `Blocked:` leaves by a line of theirs written to it, which the reply
to that line settles (`written-to-block.test.ts`, over
`extensions/away-workflow/here.ts`). A run that line began and no
reply ends, stopped, wordless or cut by its session starting again,
settles nothing: the ask stands answered until the next reply
(`written-no-reply.test.ts`, over the same file and
`extensions/away-workflow/kept-wants.ts`). While they are away, a reply to a
peer or to background work is no word on the block
(`block-stands-through-a-peer-reply.test.ts`, over
`extensions/away-workflow/block-stands.ts`), nor on a question that
stands (`question-stands-through-a-peer-reply.test.ts`, over
`extensions/away-workflow/question-stands.ts` and `asks-stand.ts`,
which wires the two). With them here the question stands the same
way through a run no line of theirs was written to it began
(`question-stands-with-their-person-here.test.ts`).
