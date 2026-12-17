# Commands Waiting to Agree

The commands that broke a point of docs/commands.md before commands-agree
held it, each with the points it still breaks, waiting while it comes to
agree. The check fails on a command breaking a point it doesn't wait on, and
on one waiting on a point it keeps, so the list only shrinks.

A point that joins the check lists the commands that break it once, in the
change that adds it, and shrinks from there. On 2 December 2026 five joined,
from the page's rules: `usage`, `screen`, `bare`, `wrong` and `quick`. Most
entries wait on `bare`, a command with words under it that does something
typed bare, and `screen`, a help past 24 lines. The check says how to keep
each. On 4 December 2026 `options` joined with no entry: the five commands
that broke it were put right in the change that added it. On 17 December
2026 the check began to read a wrapper whose name Nix works out, which had
passed unseen: one whose programs it's given none of waits whole, by its
name with NAME where it's worked out, as `mycelium-acts-NAME` does, and
wrappers that spell no name wait by their file's path.

Each entry is a file of its own, named for the command it waits on, as
`tests/rules/waiting.nix` reads them, so two changes adding or taking off
different entries never meet in one file.

Many entries because each entry is a file of its own: were the list to grow
past 40, the folder grows with it rather than splitting by what each is for.
