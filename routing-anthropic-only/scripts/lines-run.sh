#!/usr/bin/env bash
# The one-line surfaces on a machine with Anthropic models only: Sonnet 5.5 and Haiku 5.5 under
# the standing text about one-line surfaces, and each as the rewriter of Opus's draft, beside
# Opus under that text, Astra's rewrite of Opus's draft and Astra's own.
cd "$(dirname "$(realpath "$0")")" || exit 1
export KIMI_FAST=1
export ASKS=line,strip,look
echo "== linesA $(date -u +%H:%MZ)"
WRITERS="sonnet,sonnet@medium,haiku" GUARDS=guided+lines AT_ONCE=8 python3 ladder.py write
WRITERS="opus>sonnet,opus>haiku" GUARDS=guided AT_ONCE=8 python3 ladder.py write
WRITERS="sonnet,sonnet@medium,haiku" GUARDS=guided+lines python3 ladder.py quiz
WRITERS="opus>sonnet,opus>haiku" GUARDS=guided python3 ladder.py quiz
SETNAME=linesA CANDS="astra:guided,opus:guided+lines,opus>astra:guided,sonnet:guided+lines,sonnet@medium:guided+lines,haiku:guided+lines,opus>sonnet:guided,opus>haiku:guided" python3 ladder.py readset
echo "== done $(date -u +%H:%MZ)"
