# Commands Waiting to Agree

The commands that broke a point of docs/commands.md's convention before
commands-agree, each with the points it still breaks, waiting while it comes
to agree. The check fails on a command breaking a point it doesn't wait on,
and on one waiting on a point it keeps, so the list only shrinks.

Each entry is a file of its own, named for the command it waits on, as
`tests/rules/waiting.nix` reads them, so two changes adding or taking off
different entries never meet in one file.

Many entries because each entry is a file of its own: were the list to grow
past 40, the folder grows with it rather than splitting by what each is for.
