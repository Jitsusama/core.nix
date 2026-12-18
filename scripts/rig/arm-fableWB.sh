#!/usr/bin/env bash
# A failed read handed back: Fable at medium rewrites the words (--ask mend).
here=$(dirname "$(realpath "$0")")
MODEL=anthropic/claude-fable-5-2 THINKING=medium exec bash "${here}/model-dressed.sh" "$@"
