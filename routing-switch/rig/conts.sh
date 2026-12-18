#!/usr/bin/env bash
# The six continuations, one after another (each is one heavy run).
S=/world/node/cache/pi/agentic-harness.pi/quest-workspace/QEST-20261217-Z01P8D
F=anthropic/claude-fable-5-2; O=anthropic/claude-opus-5-5; N=anthropic/claude-sonnet-5-5; K=anthropic/claude-haiku-5-5; X=openai/gpt-6.3-astra
mkdir -p "${S}/cont"
while read -r name task a b k; do
  [[ -f ${S}/cont/${name}/record.json ]] && continue
  until awk '{exit !($1 < 40)}' /proc/loadavg; do sleep 15; done
  python3 "${S}/rig/cont.py" "${name}" "${task}" "${a}" "${b}" "${k}" > "${S}/cont/${name}.log" 2>&1
  echo "$(date -u +%T) ${name} rc=$?"
done <<LIST
${LIST:-c1-h1-fable-opus h1 $F $O 6
c2-h2-fable-astra h2 $F $X 8
c3-h3-fable-haiku h3 $F $K 8
c4-h4-fable-sonnet h4 $F $N 8
c5-x1-opus-astra x1 $O $X 8
c6-x2-astra-fable x2 $X $F 8}
LIST
echo conts done
