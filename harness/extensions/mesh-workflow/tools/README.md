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
(a wait its node stopped answering), `sense-refused.ts` (a want
refused for now, kept until its unit is open) and `sense-sources.ts`
(what the machine's node says may be sensed there, read before a
want is said) are its parts. The
same holds of `end`, `need`, `recall`, `send`, whose
`send-gone-asker.ts` is what becomes of an answer to an asker a
node let go and `send-known-lately.ts` the addresses written to
with no presence, and `sprout`, whose
`sprout-ramus.ts` is a call's title, the ramus germinated for a
piece of the session's hypha, whose `sprout-folder.ts` is what a
refused folder is answered, and whose `sprout-tolerates.ts` is the
keys of the taints a start's work tolerates. What each
tool is for is said in [the extension's notes](../README.md) and in
the file's own opening comment.
