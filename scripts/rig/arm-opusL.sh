#!/usr/bin/env bash
# Arm c, layout: Opus 5.5 at high, told the rules, builds from fableWM's words, runs the
# cold read and mends a failed one itself (--ask layout).
here=$(dirname "$(realpath "$0")")
MODEL=anthropic/claude-opus-5-5 THINKING=high exec bash "${here}/model-dressed.sh" "$@"
