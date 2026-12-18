#!/usr/bin/env bash
# What named-acts.nix's act that reaches one host runs, with the
# shell's own words alone, since an act is handed no path: it says the
# one word it was handed and the way out it was told of, reads the one
# file of the account's home it may see and one it may not, saying each
# only where it could, names each network the kernel shows it, and asks
# the way out for the host it reaches, for another, for another port
# and for a plain page, saying how each was answered and, where it was
# joined, the last line the far end said. Then it dials the host with
# no way out between, saying so only where that worked.
echo "handed ${1}"
echo "told ${HTTPS_PROXY:-} ${https_proxy:-}"
if read -r word 2> /dev/null < /home/someone/seen/word; then
  echo "sees ${word}"
fi
if read -r word 2> /dev/null < /home/someone/hidden; then
  echo "sees ${word} too"
fi
while read -r name _; do
  case ${name} in
    *:) echo "sees ${name%:}" ;;
    *) ;;
  esac
done < /proc/net/dev

asks() {
  local answered line last=""
  exec 3<> /dev/tcp/127.0.0.1/3128
  printf '%s HTTP/1.1\r\n\r\n' "${1}" >&3
  IFS=$' \r' read -r _ answered _ <&3
  if [[ ${answered} == 200 ]]; then
    read -r _ <&3
    printf 'GET /said HTTP/1.0\r\n\r\n' >&3
    while read -r line; do
      last=${line}
    done <&3
    echo "${1}: ${answered}, ${last}"
  else
    echo "${1}: ${answered}"
  fi
  exec 3>&-
}
asks "CONNECT pages.example:443"
asks "CONNECT other.example:443"
asks "CONNECT pages.example:80"
asks "GET http://pages.example/said"
if (exec 3<> /dev/tcp/pages.example/443) 2> /dev/null; then
  echo "dialled it with no way out between"
fi
