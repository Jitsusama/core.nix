#!/usr/bin/env bash
# Wait until at least N finished pages (default 1) stand unmeasured, or the queue has ended; then
# print them as "<run> <port>" (served), the queue's last lines and the load.
S=$(cd "$(dirname "$0")" && pwd)
n=${1:-1}; most=${2:-3000}; t=0
while (( t < most )); do
  got=$(bash "$S/p3/serve_new.sh" 2>&1)
  if [[ -n $got && $(wc -l <<< "$got") -ge $n ]] || ! pgrep -f 'rig/page_queue2\.sh' > /dev/null; then break; fi
  sleep 30; t=$((t + 30))
done
echo "$got"; echo "--"; tail -n 4 "$S/p3/queue.out"; cat /proc/loadavg; date -u +%TZ
