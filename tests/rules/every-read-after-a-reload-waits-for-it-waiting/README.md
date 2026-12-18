# Reads Waiting on Their Reload's Load

How many reads each QML file took from a FileView right after its reload,
with nothing waiting for the load that reload began, before
`every-read-after-a-reload-waits-for-it` held them: such a read answers with
what the file said before the reload. Each waits for its view to say
`blockAllReads: true`, or for a `waitForJob()` between the two. The check
fails on a file holding more than it waits with, and on one holding fewer
until its count is lowered, so the list only shrinks.

`launcher/StartsLeft.qml`'s one, in `followed`, is mended by the change that
proves it on a machine, a kept start's change taken at once, which takes its
entry off as it lands.

Each entry is a file of its own, named for the path it waits on with each
"/" as "+", as `tests/rules/waiting.nix` reads them.
