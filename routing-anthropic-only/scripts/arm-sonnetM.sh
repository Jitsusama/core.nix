#!/usr/bin/env bash
# The dressed arm on anthropic/claude-sonnet-5-5 at medium thinking.
here=$(dirname "$(realpath "$0")")
MODEL=anthropic/claude-sonnet-5-5 THINKING=medium exec bash "${here}/model-dressed.sh" "$@"
