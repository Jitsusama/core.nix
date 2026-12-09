# Slack's Stand-Ins

What the shell stands beside SlackUnreads.qml, so `../read-there.qml` runs it
in offscreen Quickshell without a daemon or the shell's notices: Slack's daemon,
what it holds, and the notices it reads. Each file opens saying what it stands in
for, and the check that lays them out is `slack-reads-a-notice-read-there-once`
in `../../checks.nix`.

`../search.qml` runs SlackSearch.qml the same way, beside the daemon and what
it holds again, the launcher's Provider, the shell's words and a message's
row; its check is `slack-search-keeps-any-words`.
