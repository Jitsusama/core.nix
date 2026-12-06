# Bound Functions Waiting to Follow the Launcher's Open

The functions that read the launcher's own `open` and were bound to a
property before every-source-follows-the-launchers-open, the launcher's
check in `modules/quickshell/checks/core.nix`, each as its file under
`modules/` and its name, with how many times a binding called it then.
One of `launcher/Provider.qml`'s, which every source has as its own,
would wait under the source that binds it; none does now. What they do
as the launcher opens is still told in the launcher's turn, so an
opening's stall leaves it in "opening" with no source named. Each waits
for the binding to ask `openHere()` and its handlers to keep the
launcher's own, which wants a probe of what the
launcher's own handler reads of the source before any source has heard.
The check fails on one a binding calls more times than it waits, and on
one waiting more times than bindings call it now, so the list only
shrinks. A count says how many bindings lean on a function, not which: a
change that moves one off and binds another passes unseen, so a count
raised, or kept where a binding moved, is for its reviewer to ask about.

Each entry is a file of its own, named for the file and function it waits
on, each "/" as "+" and the space as "@", as `tests/rules/waiting.nix`
reads them, so two changes taking off different entries never meet in one
file. The list is kept here, beside every other rule's, though its check
is the launcher's: merge-net knows an entry by this place, and reruns only
that check when main moves one under a change it's merging.
