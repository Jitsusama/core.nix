# shellcheck shell=bash disable=SC2154 # checks.nix gives report, and stdenv gives out.
# The hardware-report-writes-every-part check's builder. It runs the
# report where nearly nothing it asks is there, a build's sandbox, and
# fails unless it still ends 0, prints the folder it was given, writes
# each part's file there with a command's own exit beside one that
# failed, answers its help with its name first and refuses a second
# folder with 64 and nothing written.

parts="audio boot camera devices display firmware journal kernel network power"
parts+=" security sensors storage system"

said=$("${report}" "${TMPDIR}/report")
if [[ ${said} != "${TMPDIR}/report" ]]; then
  echo "hardware-report printed '${said}', not the folder it was given"
  exit 1
fi
for part in ${parts}; do
  if [[ ! -s ${TMPDIR}/report/${part}.txt ]]; then
    echo "hardware-report wrote nothing of ${part}, where every part gets a file"
    exit 1
  fi
done
wrote=("${TMPDIR}/report"/*)
if [[ ${#wrote[@]} -ne 14 ]]; then
  echo "hardware-report wrote ${#wrote[@]} files, where this check names 14 parts"
  exit 1
fi
if ! grep -q '^(exit 127)$' "${TMPDIR}/report/boot.txt"; then
  echo "hardware-report didn't write down the exit of a command that isn't there:"
  cat "${TMPDIR}/report/boot.txt"
  exit 1
fi

help=$("${report}" --help)
if [[ ${help} != "hardware-report  "* ]]; then
  echo "hardware-report's help doesn't open with its name: ${help%%$'\n'*}"
  exit 1
fi

status=0
"${report}" "${TMPDIR}/one" "${TMPDIR}/two" 2>/dev/null || status=$?
if [[ ${status} -ne 64 || -e ${TMPDIR}/one || -e ${TMPDIR}/two ]]; then
  echo "hardware-report given two folders ended ${status} or wrote one, where it refuses with 64"
  exit 1
fi
touch "${out}"
