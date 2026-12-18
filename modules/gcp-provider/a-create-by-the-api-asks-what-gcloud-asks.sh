# shellcheck shell=bash
# The check a-create-by-the-api-asks-what-gcloud-asks: create-body.jq
# makes, of the words gcloud's `instances create` is given for a
# machine, the body gcloud itself sends the cloud for those words, so
# a machine made by Compute Engine's API is the one gcloud would have
# made.
#
# gcloud-creates.json holds what gcloud sent, a machine a line: the
# words it was given, the files its --metadata-from-file named, and
# the body of its POST, for an agent's spot machine with its data
# disk filled of a snapshot, blank and a clone, the person's kept
# one, a room that builds and a room made as an account. Each was
# written by gcloud 593.0.0 on 18 December, asked for the create
# with --log-http, a made-up project and a token no cloud takes: it
# writes the request it would send, and the cloud answers 401. A
# word a make comes to say is added there the same way.
#
# - Of each machine's words and files the program makes that body,
#   field for field, given the files on its input as the provider
#   gives them (api.sh's api_body), a startup script larger than
#   one word of a command may be among them.
# - It makes none of a word it holds no translation of, a word said
#   twice, a word that is no flag, words that leave one of them out,
#   a run's length that isn't seconds, a label with no value, a data
#   disk kept past its VM, an account said beside none, or files
#   other than the ones its words name: the provider then asks
#   gcloud (provider.sh's asks_create).
#
#   bash a-create-by-the-api-asks-what-gcloud-asks.sh create-body.jq gcloud-creates.json
set -euo pipefail

program=$1
held=$2

fail() {
  printf 'a-create-by-the-api-asks-what-gcloud-asks: %s\n' "$1" >&2
  exit 1
}

# The program as the provider asks it (api.sh's api_body): the files
# on its input, each a line, and the words after these.
asks=(
  jq -ncSe --arg name made-gcp-machine-owner1-1797580545 --arg zone us-central1-a
  --arg project made-up-project --arg api https://compute.googleapis.com/compute/v1
  --slurpfile files /dev/stdin --from-file "${program}" --args --
)

count=$(jq length "${held}")
((count >= 6)) || fail "gcloud-creates.json holds ${count} creates, not the six kinds of machine a make asks for"
for ((nth = 0; nth < count; nth++)); do
  said=$(jq -r --argjson nth "${nth}" '.[$nth].said' "${held}")
  listed=$(jq -r --argjson nth "${nth}" '.[$nth].words[]' "${held}")
  mapfile -t words <<<"${listed}"
  files=$(jq -c --argjson nth "${nth}" '.[$nth].files[]' "${held}")
  wanted=$(jq -cS --argjson nth "${nth}" '.[$nth].body' "${held}")
  made=$("${asks[@]}" "${words[@]}" 2>&1 <<<"${files}") || fail "it made no body for ${said}: ${made}"
  [[ "${made}" = "${wanted}" ]] || fail "for ${said} it made ${made}, where gcloud sent ${wanted}"
done

# A startup script of 200,001 bytes, its last a newline, past the
# 131,072 one word of a command may be, is in the body whole.
right=$(jq -r '.[3].words[]' "${held}")
mapfile -t words <<<"${right}"
[[ "${right}" = *startup-script=* ]] || fail "gcloud-creates.json's fourth machine has no startup script"
large=$(printf '%0200000d' 0)
files=$(jq -c '.[3].files[] | select(.key != "startup-script")' "${held}")
files+=$'\n'$(jq -Rsc '{key: "startup-script", value: .}' <<<"${large}")
made=$("${asks[@]}" "${words[@]}" <<<"${files}" |
  jq -r '.metadata.items[] | select(.key == "startup-script") | .value | length') ||
  fail "it made no body of a startup script larger than a word of a command"
[[ "${made}" = 200001 ]] || fail "of a startup script of 200,001 characters its body held ${made:-none}"

# What it makes no body of, each the first machine's words with one
# thing wrong, said before a bar, then the rule that refuses it, as
# the program says it, before a second: so each rule is held by a
# row that reaches it, and no other rule stands in for one gone.
right=$(jq -r '.[0].words[]' "${held}")
files=$(jq -c '.[0].files[]' "${held}")
wrong=(
  "a word it holds no translation of|no translation of can-ip-forward|${right}"$'\n'"--can-ip-forward"
  "a word said twice|a word said twice|${right}"$'\n'"--max-run-duration=900s"
  "a word that is no flag|a word that is no flag|${right}"$'\n'"stray=x"
  "a plain word without its dashes|a word that is no flag|${right}"$'\n'"restart-on-failure"
  "words that leave --no-address out|no no-address|${right/--no-address$'\n'/}"
  "words that leave the image out|no one image|${right/--image=made-gcp-machine-node-standin$'\n'/}"
  "a run's length that isn't seconds|no seconds|${right/--max-run-duration=600s/--max-run-duration=10m}"
  "a label with no value|no pair|${right/--labels=owner=somebody,/--labels=owner,}"
  "a data disk kept past its VM|a disk kept past its VM|${right/,auto-delete=yes,/,auto-delete=no,}"
  "an account said beside none|an account said twice|${right}"$'\n'"--service-account=a@b.c"$'\n'"--scopes=d"
)
for each in "${wrong[@]}"; do
  what=${each%%|*}
  each=${each#*|}
  [[ "${each#*|}" != "${right}" ]] || fail "the case of ${what} changes nothing in the words"
  mapfile -t words <<<"${each#*|}"
  if made=$("${asks[@]}" "${words[@]}" 2>&1 <<<"${files}"); then
    fail "it made a body of ${what}: ${made}"
  fi
  [[ "${made}" = *": ${each%%|*}" ]] || fail "of ${what} it said ${made}, not: ${each%%|*}"
done
# Nor of files other than the ones its words name: one more, and one
# fewer.
mapfile -t words <<<"${right}"
if made=$("${asks[@]}" "${words[@]}" 2>&1 <<<"${files}"$'\n''{"key":"stray","value":"x"}'); then
  fail "it made a body of a file no word names: ${made}"
fi
[[ "${made}" = *": files other than --metadata-from-file names" ]] || fail "of a file no word names it said ${made}"
fewer=$(sed 1d <<<"${files}")
if made=$("${asks[@]}" "${words[@]}" 2>/dev/null <<<"${fewer}"); then
  fail "it made a body without a file its words name: ${made}"
fi
