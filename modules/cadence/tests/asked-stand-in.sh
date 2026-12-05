# shellcheck shell=bash
# Stands in for `cadence axes --asked WORDS` in the launcher's Asked For
# check (modules/quickshell/tests/asked-served.qml). With ASKED_READ set to
# unread it fails as cadence does when it can't run, so cadence-spec heads
# Asked For unread in the launcher's words; otherwise it prints two seats
# as cadence words them, the first not on its two pains and the second on
# its one, each pain inside its seat, and the head saying how many nobody
# is on. Asked for Spec's axes (--served), it has none, as Spec isn't
# what's checked here.
if [ "${2:-}" = --served ]; then
  echo '{"head": {"key": "head:spec", "place": "spec", "said": "in spec"}, "rows": []}'
  exit 0
fi
if [ "${ASKED_READ:-}" = unread ]; then
  echo "cadence: what he asked for is unread, as it's a stand-in told so" >&2
  exit 1
fi
cat <<'EOF'
{
  "head": {"key": "head:asked", "place": "asked", "said": "2 of 3 with no one on it",
    "glyph": "failed"},
  "rows": [
    {
      "key": "row:asked:SEAT01", "thing": "seat:asked:SEAT01", "place": "asked",
      "kind": "seat", "depth": 0, "name": "Split the Launcher's Words", "owner": "SEAT01",
      "glyph": "failed", "side": [{"said": "2 open"}, {"said": "not on it"}],
      "acts": [{"key": "verb:more", "step": "rows"}],
      "drawer": {"eyebrow": "asked for \u00b7 answered by",
        "title": "Split the Launcher's Words", "facts": []}
    },
    {
      "key": "row:asked:SEAT01:1795712401", "thing": "pain:SEAT01:1795712401",
      "place": "asked", "kind": "pain", "depth": 1, "parent": "row:asked:SEAT01",
      "name": "why is every word in one file", "owner": "SEAT01", "side": [],
      "acts": [
        {"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "SEAT01"}},
        {"key": "verb:copy", "copy": "why is every word in one file"}
      ],
      "drawer": {"eyebrow": "asked for \u00b7 open", "title": "why is every word in one file",
        "facts": []}
    },
    {
      "key": "row:asked:SEAT01:1795712402", "thing": "pain:SEAT01:1795712402",
      "place": "asked", "kind": "pain", "depth": 1, "parent": "row:asked:SEAT01",
      "name": "say what moved", "owner": "SEAT01", "side": [{"said": "fix named"}],
      "acts": [
        {"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "SEAT01"}},
        {"key": "verb:copy", "copy": "say what moved"}
      ],
      "drawer": {"eyebrow": "asked for \u00b7 open", "title": "say what moved", "facts": []}
    },
    {
      "key": "row:asked:SEAT02", "thing": "seat:asked:SEAT02", "place": "asked",
      "kind": "seat", "depth": 0, "name": "Keep the Bar Fast", "owner": "SEAT02",
      "side": [{"said": "1 open"}], "acts": [{"key": "verb:more", "step": "rows"}],
      "drawer": {"eyebrow": "asked for \u00b7 answered by", "title": "Keep the Bar Fast",
        "facts": []}
    },
    {
      "key": "row:asked:SEAT02:1795712403", "thing": "pain:SEAT02:1795712403",
      "place": "asked", "kind": "pain", "depth": 1, "parent": "row:asked:SEAT02",
      "name": "the bar is slow", "owner": "SEAT02", "side": [],
      "acts": [
        {"key": "verb:agent:talk", "ask": {"ask": "talk", "address": "SEAT02"}},
        {"key": "verb:copy", "copy": "the bar is slow"}
      ],
      "drawer": {"eyebrow": "asked for \u00b7 open", "title": "the bar is slow", "facts": []}
    }
  ]
}
EOF
