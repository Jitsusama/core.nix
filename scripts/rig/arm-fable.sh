#!/usr/bin/env bash
# Arm a: Fable alone at high, the whole ask (brief.md).
here=$(dirname "$(realpath "$0")")
MODEL=anthropic/claude-fable-5-2 THINKING=high exec bash "${here}/model-dressed.sh" "$@"
