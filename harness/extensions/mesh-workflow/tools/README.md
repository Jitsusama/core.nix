# Tools

The mesh's tools, one a file: what a session calls to send, read,
hold, sense, sprout and end. `../tools.ts` registers each with pi;
none registers itself.

Many entries because each file is one tool, or one part of a tool
that changes for its own reason, and `../tools.ts` and the tests
import each by name; folders would only add a level every import
then names.

A tool past one file keeps its name as the others' opening word:
`sense.ts` is `mesh_sense`, and `sense-words.ts` (what it says),
`sense-judged.ts` (a want's first judgement), `sense-carried.ts`
(what a wait carries through a move or a start), `sense-cut.ts`
(a wait its node stopped answering) and `sense-refused.ts` (a want
refused for now, kept until its unit is open) are its parts. The
same holds of `end`, `need`, `recall` and `send`. What each
tool is for is said in [the extension's notes](../README.md) and in
the file's own opening comment.
