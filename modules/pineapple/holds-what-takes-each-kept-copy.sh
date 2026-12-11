#!/usr/bin/env bash
# Shows the mycelium named second each copy pineapple hands a node, by
# the script named first, and holds that script on two planted files:
# it must pass the copies named third, fail on the file named fourth,
# a copy that is taken and then one holding a field no room keeps,
# naming the second line alone, and fail on the file named fifth,
# which holds no line. What the script says of a planted file is kept
# in the folder this runs in, as `said`.
#
#   holds-what-takes-each-kept-copy.sh TAKES MYCELIUM COPIES PLANTED NONE
set -euo pipefail

takes=$1
mycelium=$2
copies=$3
planted=$4
none=$5

bash "$takes" "$mycelium" "$copies"
if bash "$takes" "$mycelium" "$planted" >said; then
  echo "a copy holding a field no room keeps was passed as taken:"
  cat said
  exit 1
fi
if ! grep -q ": line 2: " said || grep -q ": line 1: " said; then
  echo "of a copy taken and then one refused, the second alone should be named:"
  cat said
  exit 1
fi
if bash "$takes" "$mycelium" "$none" >said; then
  echo "a file of no copies was passed, though nothing was shown:"
  cat said
  exit 1
fi
