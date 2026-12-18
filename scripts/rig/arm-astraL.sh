#!/usr/bin/env bash
# Arm b, layout: Astra at high, told the rules, builds from fableWM's words, runs the cold
# read and mends a failed one itself (--ask layout).
here=$(dirname "$(realpath "$0")")
MODEL=openai/gpt-6.3-astra THINKING=high exec bash "${here}/model-dressed.sh" "$@"
