#!/usr/bin/env bash
# Serve every finished run's ./site on a loopback port of its own, so a page that names
# its files from the root is served as built. Prints "<run> <port>" for each finished run
# not yet measured by evaluate.js; a run already served is left alone. With `all`, prints
# every finished run. (CMASIM's serve_new.sh, for one queue list that holds both kinds of line.)
#
# A run's port is written to ports.list the first time it is served and read from there
# ever after, and a port whose server stands in another folder is refused aloud.
cd "$(dirname "$0")" || exit 1
touch ports.list
# A page by two models (a `duo` line) is its layout run's.
awk '$1 == "duo" { print $2, $4, $5; next } NF { print $1, $2, $3 }' queue.list back.list gate.list 2> /dev/null | while read -r brief arm run; do
  name="${brief}-${arm}-${run}"
  site="$(pwd)/runs/${name}/work/site"
  [[ -f "runs/${name}/done" && -f "${site}/index.html" ]] || continue
  [[ ${1:-} != all && -f "eval/${name}.json" ]] && continue
  port=$(awk -v n="${name}" '$1 == n { print $2 }' ports.list)
  if [[ -z ${port} ]]; then
    port=$(awk 'BEGIN { m = 14000 } $2 > m { m = $2 } END { print m + 1 }' ports.list)
    echo "${name} ${port}" >> ports.list
  fi
  pid=$(pgrep -f "http.server ${port} " | head -1)
  if [[ -z ${pid} ]]; then
    (cd "${site}" && exec setsid nohup python3 -m http.server "${port}" --bind 127.0.0.1) > /dev/null 2>&1 < /dev/null &
  elif [[ "$(readlink "/proc/${pid}/cwd")" != "${site}" ]]; then
    echo "port ${port} serves $(readlink "/proc/${pid}/cwd"), not ${name}" >&2
    exit 1
  fi
  echo "${name} ${port}"
done
