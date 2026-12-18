#!/usr/bin/env bash
# The waiting tests, each on a trunk of its own (no other run shares a word of it past the
# system prompt and tools): back within the hour, back after it, idle past the hour with the
# session alive, and idle past the hour with the session gone.
S=/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D
T=${HOME}/.local/state/pi/agentic-harness.pi/work/trees/worktree-github-Jitsusama-core.nix-qest-20261215-nw0krt-routing-switch
F=anthropic/claude-fable-5-2
one() { python3 "${S}/rig/drive.py" "${S}/runs/$1" "${T}" "${S}/runs/$1.json" --session-dir "${S}/runs/$1/sessions" --model "${F}" --thinking high > "${S}/runs/$1.log" 2>&1; }
one tm1-back50 &
sleep 100
one tm2-back70 &
sleep 100
one tm3-idle-live &
sleep 100
one tm4-idle-dead-prep
date -u > "${S}/runs/tm4.prepared"
sleep 4260
bash "${S}/rig/arm.sh" tm4-cold-stay "${S}/trunks/tm4.jsonl" cold-stay "${F}" &
bash "${S}/rig/arm.sh" tm4-cold-opus "${S}/trunks/tm4.jsonl" cold-switch "${F}" anthropic/claude-opus-5-5 &
bash "${S}/rig/arm.sh" tm4-cold-astra "${S}/trunks/tm4.jsonl" cold-switch "${F}" openai/gpt-6.3-astra &
wait
echo timing done
