#!/usr/bin/env bash
# A session as pi alone runs it, to begin a machine's own `dress` from: no harness, no
# extensions, its state and its temporary files in the folder the trial gives it.
#
# Usage: dress STATE PROMPT, run in the tree, with TRIAL_MODEL the model's id as the
# trial's models.toml names it and TRIAL_EFFORT the arm's effort.
set -o errexit -o nounset -o pipefail
state=$1
prompt=$2
# The trial sets both for every session; said here, so a run by hand fails by name.
asked=${TRIAL_MODEL:?is the id models.toml gives the model}
effort=${TRIAL_EFFORT:?is the effort the arm names}
# pi names a model by its provider and its id.
case ${asked} in
  claude-*) model=anthropic/${asked} ;;
  gpt-*) model=openai/${asked} ;;
  gemini-*) model=google/${asked} ;;
  *) model=${asked} ;;
esac
mkdir -p "${state}/sessions"
# Read apart from the command, so a prompt that can't be read stops this here.
words=$(cat "${prompt}")
exec pi --no-extensions --session-dir "${state}/sessions" -p --mode json \
  --model "${model}" --thinking "${effort}" "${words}"
