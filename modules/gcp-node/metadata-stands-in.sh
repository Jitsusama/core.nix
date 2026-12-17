# shellcheck shell=bash # writeShellScriptBin gives it bash, as curl.
# The metadata server a test keeps from with node-said
# (a-made-machine-keeps-what-its-metadata-says.sh, checks.nix), standing
# in for curl: it answers each path below instance/ from the file of that name
# under ${answers}, a folder's as its names one a line, as the server
# lists attributes/, and fails as curl -f does on any other. How it was
# asked is kept beside ${answers}, a line an ask, each word quoted, so
# where one word ends and the next begins is kept too.
printf '%q ' "$@" >>"${answers:?}.asked"
printf '\n' >>"${answers:?}.asked"
url=${*: -1}
asked=${answers:?}/${url#*/computeMetadata/v1/instance/}
if [[ -d ${asked} ]]; then
  ls -1 -- "${asked}"
else
  cat -- "${asked}" 2>/dev/null || exit 22
fi
