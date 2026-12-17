# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# reads-back-what-it-sealed: second-copy run whole against a stand-in for
# ssh that keeps the far machine in a folder, with a key made here. A full
# copy lands sealed and signed, a day later a differential, a file reads
# back out of each byte for byte, the older differential goes only once a
# newer is kept, a root past its bound is left out and said, a forged copy
# is refused, a silent far machine stands the run down and a stale copy
# fails it, a line of the kept list no run wrote reaches no shell, and
# roots too large for the bound send nothing.
#   bash reads-back-what-it-sealed.sh SECOND_COPY
set -euo pipefail

program=$1
here=$(mktemp -d)
home=${here}/home
far=${here}/far
mkdir -p "${home}/Documents/deep" "${home}/Pictures" "${home}/big" "${home}/checkouts" \
  "${home}/.keys" "${home}/.browser/Cache" "${far}"

fail() {
  echo "reads-back-what-it-sealed: $*" >&2
  exit 1
}

# The far machine: any ssh line's last word is run in its folder, and it
# answers nothing while the file silent is there.
cat >"${here}/ssh" <<EOF
#!${BASH}
[[ ! -e ${here}/silent ]] || exit 255
cd ${far} && exec ${BASH} -c "\${!#}"
EOF
chmod +x "${here}/ssh"

age-keygen -o "${here}/identity" 2>/dev/null
ssh-keygen -q -t ed25519 -N '' -f "${here}/signer"

echo "a letter kept nowhere else" >"${home}/Documents/deep/letter.txt"
echo "a note at the top of the home" >"${home}/note.txt"
echo "a picture" >"${home}/Pictures/one.jpg"
echo "a key" >"${home}/.keys/id"
echo "fetched again" >"${home}/.browser/Cache/blob"
echo "a bookmark" >"${home}/.browser/Bookmarks"
echo "held by a remote" >"${home}/checkouts/code"
head -c 300000 /dev/urandom >"${home}/big/film"
# tar keeps the time of its list to the second, and copies again whatever
# was written within that second, so the files age past one before a copy.
sleep 2

settings=${here}/settings.json
settings_with() {
  jq -n --arg here "${here}" --arg recipient "$(age-keygen -y "${here}/identity")" \
    --arg signer "$(cut -d' ' -f1,2 "${here}/signer.pub")" --argjson full_most "$1" '{
      home: ($here + "/home"), state: ($here + "/state"), machine: "a-machine",
      roots: [".keys", ".browser", ".gone"], plain: true, leaveOut: ["checkouts"],
      without: [".browser/Cache"],
      rootMost: 200000, fullMost: $full_most, most: 4000000, writesMost: 1000000,
      everyHours: 24, fullEveryDays: 30, staleDays: 7,
      recipients: [$recipient], identities: ["/nowhere/identity", ($here + "/identity")],
      to: { host: "far", folder: "copies/a-machine", sum: "sha256sum" },
      ssh: [($here + "/ssh"), "-o", "BatchMode=yes"], rate: null,
      sign: { key: ($here + "/signer"), agent: null, signer: $signer },
      standDownWhile: [["test", "-e", ($here + "/a-call")]]
    }' >"${settings}"
}
settings_with 1000000

# Runs the program and says how it ended, keeping what it said.
ends() {
  local ended=0
  "${program}" "$@" >"${here}/said" 2>&1 || ended=$?
  echo "${ended}"
}
copies() { find "${far}/copies/a-machine" -name '*.age' | wc -l; }
# Sets every kept copy's time back by days, as if they had passed.
days_pass() {
  jq -c --argjson by "$(($1 * 86400))" '.at -= $by' "${here}/state/kept.jsonl" >"${here}/aged"
  mv "${here}/aged" "${here}/state/kept.jsonl"
}

# A call on stands the run down before it reaches for anything.
touch "${here}/a-call"
[[ $(ends run "${settings}") == 75 ]] || fail "a run during a call ended otherwise than 75: $(<"${here}/said")"
rm "${here}/a-call"

# A silent far machine stands a first run down too.
touch "${here}/silent"
[[ $(ends run "${settings}") == 75 ]] || fail "a run with the far machine silent ended otherwise than 75: $(<"${here}/said")"
rm "${here}/silent"

# The first run sends a full copy, sealed and signed, and says what it left out.
[[ $(ends run "${settings}") == 0 ]] || fail "the first run failed: $(<"${here}/said")"
[[ $(copies) == 1 ]] || fail "the first run left $(copies) copies on the far machine, not one"
full=$(find "${far}/copies/a-machine" -name '*-full.tar.zst.age')
[[ -n ${full} && -s ${full}.sig ]] || fail "the full copy or its signature is missing: $(ls "${far}/copies/a-machine")"
! grep -q "a letter kept nowhere else" "${full}" || fail "the full copy holds a file's words unsealed"
grep -q "left out big" "${here}/said" || fail "the run didn't say it left out the root past its bound: $(<"${here}/said")"
"${program}" status "${settings}" | grep -q "big (" || fail "status doesn't name the root left out"
[[ -e ${far}/copies/a-machine/HOW-TO-OPEN.txt ]] || fail "no note beside the copies says how to open one"

# The same day nothing more is owed.
[[ $(ends run "${settings}") == 0 && $(copies) == 1 ]] || fail "a second run the same day sent a copy or failed: $(<"${here}/said")"

# A day on, with a file changed, a differential joins the full.
days_pass 2
echo "a letter, written again" >"${home}/Documents/deep/letter.txt"
[[ $(ends run "${settings}") == 0 ]] || fail "the differential's run failed: $(<"${here}/said")"
[[ $(copies) == 2 ]] || fail "after a differential the far machine holds $(copies) copies, not two"

# Each file reads back as it is: the changed one out of the differential,
# the others out of the full, and nothing the settings leave out.
read_back() {
  rm -rf "${here}/back"
  [[ $(ends restore "${settings}" "$1" "${here}/back") == 0 ]] || fail "$1 didn't read back: $(<"${here}/said")"
  cmp -s "${home}/$1" "${here}/back/$1" || fail "$1 read back other than it is"
  grep -q "out of .*$2" "${here}/said" || fail "$1 was read out of another copy than the $2 one: $(<"${here}/said")"
}
read_back Documents/deep/letter.txt -on-
read_back note.txt -full
read_back .keys/id -full
read_back .browser/Bookmarks -full
for kept_out in .browser/Cache/blob checkouts/code big/film; do
  rm -rf "${here}/back"
  [[ $(ends restore "${settings}" "${kept_out}" "${here}/back") == 1 ]] || fail "${kept_out} is in a copy, though the settings leave it out"
done

# A newer differential replaces the older, which goes only then.
days_pass 2
first=$(find "${far}/copies/a-machine" -name '*-on-*.age')
# A copy is named for the second it was sent in, and only the kept times
# were set back, so the next one waits for a second of its own.
sleep 1
echo "another picture" >"${home}/Pictures/two.jpg"
echo "the note, written again" >"${home}/note.txt"
[[ $(ends run "${settings}") == 0 ]] || fail "the second differential's run failed: $(<"${here}/said")"
[[ $(copies) == 2 && ! -e ${first} ]] || fail "the older differential is still there, or more went than it: $(ls "${far}/copies/a-machine")"
read_back Pictures/two.jpg -on-
read_back note.txt -on-
read_back Documents/deep/letter.txt -on-
read_back .keys/id -full

# A copy laid on the far machine by another hand, sealed to the same key
# under a kept copy's name, is refused: by a restore, which unpacks none
# of it, and by the next run, which names it.
newest=$(find "${far}/copies/a-machine" -name '*-on-*.age')
cp "${newest}" "${here}/true-copy"
mkdir "${here}/forged"
echo "another hand's letter" >"${here}/forged/letter.txt"
tar --create --file=- --directory="${here}/forged" letter.txt | zstd -q |
  age --encrypt --recipient "$(age-keygen -y "${here}/identity")" >"${newest}"
rm -rf "${here}/back"
[[ $(ends restore "${settings}" letter.txt "${here}/back") == 1 ]] || fail "a forged copy's file was read back: $(<"${here}/said")"
grep -q "no good signature" "${here}/said" || fail "the restore didn't say the forged copy's signature is wrong: $(<"${here}/said")"
[[ ! -e ${here}/back/letter.txt ]] || fail "a forged copy's file was left unpacked"
[[ $(ends run "${settings}") == 1 ]] || fail "a run over a forged copy didn't fail: $(<"${here}/said")"
grep -q "changed or removed" "${here}/said" || fail "the run didn't name the copy that changed: $(<"${here}/said")"
cp "${here}/true-copy" "${newest}"

# A far machine silent for a week past the newest copy fails the run.
days_pass 8
touch "${here}/silent"
[[ $(ends run "${settings}") == 1 ]] || fail "a stale copy with the far machine silent didn't fail the run: $(<"${here}/said")"
rm "${here}/silent"

# A month on a new full replaces everything, and it still reads back.
days_pass 30
[[ $(ends run "${settings}") == 0 ]] || fail "the second full's run failed: $(<"${here}/said")"
[[ $(copies) == 1 && ! -e ${full} ]] || fail "after a second full the far machine holds more than it: $(ls "${far}/copies/a-machine")"
read_back Documents/deep/letter.txt -full

# A line in the list of what is kept that no run wrote reaches no shell.
cp "${here}/state/kept.jsonl" "${here}/true-kept"
echo '{"name":"x.tar.zst.age; touch laid-by-another","kind":"full","bytes":1,"sha256":"0","at":1}' >>"${here}/state/kept.jsonl"
for asked in run status; do
  [[ $(ends "${asked}" "${settings}") == 1 ]] || fail "${asked} went on over a line of the list no run wrote: $(<"${here}/said")"
done
[[ -z $(find "${far}" -name laid-by-another) ]] || fail "a line of the list no run wrote was run on the far machine"
cp "${here}/true-kept" "${here}/state/kept.jsonl"

# Roots past a full copy's bound send nothing.
settings_with 100
[[ $(ends run "${settings}" --full) == 1 ]] || fail "roots past the full's bound were sent: $(<"${here}/said")"
[[ $(copies) == 1 ]] || fail "a refused run changed what the far machine holds"

echo "reads-back-what-it-sealed: every case holds"
