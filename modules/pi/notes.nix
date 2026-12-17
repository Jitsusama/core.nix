# What every pi of an account reads before any project's own notes, as
# one text, so every road that lays it lays the same words: home.nix,
# at ~/.pi/agent/AGENTS.md, and a repository built on core for a machine
# with no such account, as `core.lib.piNotes`. Given a machine's own
# notes, it is those first where there are any, blank lines before and
# after them dropped and one blank line after; then how to write for
# Joel (speaking-to-joel.txt); then, a blank line between, what a
# change is held to (repository-standard.txt). Each standard is a file
# of its own, whole and byte for byte, so a change to one is one diff,
# and a .txt since its long lines are its own, which the Markdown rules
# would have wrapped. The change's standard comes last because it was
# tried there, after the one for writing, on 23 merged changes built
# again: read blind beside the same model without it on 18 of them, the
# patch with it was better on 11, worse on 5 and level on 2. A
# machine's notes that name a store path keep it as something the text
# needs, which trimming alone would drop, so what lays the text as a
# file of the store holds the path too.
{ lib }:
own:
let
  said = lib.addContextFrom own (lib.trim own);
in
lib.optionalString (said != "") (said + "\n\n")
+ builtins.readFile ./speaking-to-joel.txt
+ "\n"
+ builtins.readFile ./repository-standard.txt
