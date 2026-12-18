#!/usr/bin/env bash
# Arms b and c, words: Fable at medium writes ./words.md and ./message.md (--ask words).
here=$(dirname "$(realpath "$0")")
MODEL=anthropic/claude-fable-5-2 THINKING=medium exec bash "${here}/model-dressed.sh" "$@"
