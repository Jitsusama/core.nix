#!/usr/bin/env bash
# Arm b, the other way to mend: Astra at high as arm-astraL, but a failed read goes back to
# the words' writer (--ask layoutB).
here=$(dirname "$(realpath "$0")")
MODEL=openai/gpt-6.3-astra THINKING=high exec bash "${here}/model-dressed.sh" "$@"
