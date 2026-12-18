#!/usr/bin/env bash
# Wait until a list's runs are all read, or a bound of minutes passes, then say the count.
#   until.sh <out> <list-file> <minutes>
set -o nounset
out=$1 list=$2 minutes=$3
ends=$(($(date +%s) + minutes * 60))
while :; do
  left=0
  while read -r model arm variant directive place n; do
    [[ -z ${model} ]] && continue
    where=${place}
    [[ ${directive} == none ]] && where=x
    [[ -f ${out}/runs/${variant}-${directive}-${where}-${model}-${arm}-${n}/result.json ]] || left=$((left + 1))
  done <"${list}"
  if ((left == 0)) || (($(date +%s) >= ends)); then
    echo "${list}: ${left} left to read; $(ls "${out}"/runs/*/result.json | wc -l) read in all; load $(cut -d' ' -f1 /proc/loadavg)"
    exit 0
  fi
  sleep 60
done
