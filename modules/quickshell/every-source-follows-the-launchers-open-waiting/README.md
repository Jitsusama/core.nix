# Bound Functions Waiting to Follow the Launcher's Open

The functions that read the launcher's own `open` and were bound to a
property before every-source-follows-the-launchers-open, each as its file
under `modules/` and its name. What they do as the launcher opens is still
told in the launcher's turn, so an opening's stall leaves it in "opening"
with no source named. Each waits for the binding to ask `openHere()` and
its handlers to keep the launcher's own, which wants a probe of what the
launcher's own handler reads of the source before any source has heard.
The check fails on one that no binding calls any more, so the list only
shrinks.

Each entry is a file of its own, named for the file and function it waits
on, each "/" as "+" and the space as "@", as `tests/rules/waiting.nix`
reads them, so two changes taking off different entries never meet in one
file.
