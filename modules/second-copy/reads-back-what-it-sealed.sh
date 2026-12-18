# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# reads-back-what-it-sealed: second-copy-keep run whole against second-copy
# serve, through a stand-in for ssh that hands the keeper's words to serve
# as sshd does, with keys made here. A full copy is fetched sealed and
# signed, a day later a differential, a file reads back out of each byte
# for byte once a restore is asked and the keeper brings its copies, the
# older differential goes only once a newer is counted, a root past its
# bound is left out and said, a forged copy is refused by both ends, a
# copy signed by another key is not kept, a call rests the copy and a
# silent machine stands the keeper down, a stale copy fails the check, a
# line of either list no run wrote and an ask in other words reach no
# shell, a machine that lost its own list makes and removes nothing, and
# roots too large or a keeper with no room get nothing.
#   bash reads-back-what-it-sealed.sh SECOND_COPY SECOND_COPY_KEEP
set -euo pipefail

program=$1
keeper=$2
here=$(mktemp -d)
home=${here}/home
far=${here}/far
mkdir -p "${home}/Documents/deep" "${home}/Pictures" "${home}/big" "${home}/checkouts" \
  "${home}/.keys" "${home}/.browser/Cache"

fail() {
  echo "reads-back-what-it-sealed: $*" >&2
  exit 1
}

# The road between them: any ssh line's last word is handed to serve as
# the keeper's ask, as sshd hands it to the command a key is pinned to,
# and nothing answers while the file silent is there.
cat >"${here}/ssh" <<EOF
#!${BASH}
[[ ! -e ${here}/silent ]] || exit 255
SSH_ORIGINAL_COMMAND="\${!#}" exec ${program} serve ${here}/settings.json
EOF
chmod +x "${here}/ssh"

age-keygen -o "${here}/identity" 2>/dev/null
ssh-keygen -q -t ed25519 -N '' -f "${here}/signer"
ssh-keygen -q -t ed25519 -N '' -f "${here}/another"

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
      keeper: "its-keeper", bounds: [],
      roots: [".keys", ".browser", ".gone"], plain: true, leaveOut: ["checkouts"],
      without: [".browser/Cache"],
      rootMost: 200000, fullMost: $full_most, writesMost: 1000000,
      everyHours: 24, fullEveryDays: 30, staleDays: 7, fetchesMost: 64,
      recipients: [$recipient], identities: ["/nowhere/identity", ($here + "/identity")],
      rate: null, sign: { key: ($here + "/signer"), agent: null, signer: $signer },
      standDownWhile: [["test", "-e", ($here + "/a-call")]],
      startOnlyWhile: [["test", "!", "-e", ($here + "/on-battery")]]
    }' >"${settings}"
}
settings_with 1000000
keeps=${here}/keeps.json
# The keeper's settings, with the key it takes copies as signed by and
# the most its folder may hold.
keeps_with() {
  jq -n --arg here "${here}" --arg signer "$(cut -d' ' -f1,2 "$1.pub")" --argjson most "$2" '{
      machine: "a-machine", from: "the-machine", folder: ($here + "/far"), most: $most,
      signer: $signer, key: ($here + "/asks/key"), ssh: [($here + "/ssh"), "-o", "BatchMode=yes"]
    }' >"${keeps}"
}
keeps_with "${here}/signer" 4000000

# Runs a program and says how it ended, keeping what it said.
ends() {
  local ended=0
  "$@" >"${here}/said" 2>&1 || ended=$?
  echo "${ended}"
}
fetches() { ends "${keeper}" run "${keeps}"; }
copies() { find "${far}" -name '*.age' | wc -l; }
# Sets every counted copy's time back by days, as if they had passed.
days_pass() {
  jq -c --argjson by "$(($1 * 86400))" '.at -= $by' "${here}/state/kept.jsonl" >"${here}/aged"
  mv "${here}/aged" "${here}/state/kept.jsonl"
}

# A silent machine stands the keeper's first run down, which makes the
# key it asks with and says its public half.
touch "${here}/silent"
[[ $(fetches) == 75 ]] || fail "a run with the machine silent ended otherwise than 75: $(<"${here}/said")"
grep -qF "$(<"${here}/asks/key.pub")" "${here}/said" || fail "the keeper didn't say the public half of the key it made: $(<"${here}/said")"
rm "${here}/silent"

# A call on, or a battery, rests the copy that is owed, and the keeper
# stands down.
for resting in a-call on-battery; do
  touch "${here}/${resting}"
  [[ $(fetches) == 75 ]] || fail "a run with ${resting} there ended otherwise than 75: $(<"${here}/said")"
  [[ $(copies) == 0 ]] || fail "a copy was fetched with ${resting} there"
  rm "${here}/${resting}"
done

# A copy signed by another key than the keeper's settings name is not kept.
keeps_with "${here}/another" 4000000
[[ $(fetches) == 1 && $(copies) == 0 ]] || fail "a copy signed by another key was kept: $(<"${here}/said")"
grep -q "no good signature" "${here}/said" || fail "the keeper didn't say the signature is wrong: $(<"${here}/said")"

# Nor is one fetched into a folder with no room for it.
keeps_with "${here}/signer" 1000
[[ $(fetches) == 1 && $(copies) == 0 ]] || fail "a copy was kept past the folder's bound: $(<"${here}/said")"
grep -q "has room for" "${here}/said" || fail "the machine didn't say the keeper has no room: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed with a copy that couldn't be made"
keeps_with "${here}/signer" 4000000

# The first whole run fetches a full copy, sealed and signed, and the
# machine says what it left out.
[[ $(fetches) == 0 ]] || fail "the first run failed: $(<"${here}/said")"
[[ $(copies) == 1 ]] || fail "the first run left $(copies) copies with the keeper, not one"
full=$(find "${far}" -name '*-full.tar.zst.age')
[[ -n ${full} && -s ${full}.sig ]] || fail "the full copy or its signature is missing: $(ls "${far}")"
! grep -q "a letter kept nowhere else" "${full}" || fail "the full copy holds a file's words unsealed"
grep -q "left out big" "${here}/said" || fail "the run didn't say it left out the root past its bound: $(<"${here}/said")"
"${program}" status "${settings}" | grep -q "big (" || fail "status doesn't name the root left out"
[[ -e ${far}/HOW-TO-OPEN.txt ]] || fail "no note beside the copies says how to open one"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check failed with a copy kept as sent: $(<"${here}/said")"

# The same day nothing more is owed.
[[ $(fetches) == 0 && $(copies) == 1 ]] || fail "a second run the same day fetched a copy or failed: $(<"${here}/said")"

# A day on, with a file changed, a differential joins the full.
days_pass 2
echo "a letter, written again" >"${home}/Documents/deep/letter.txt"
[[ $(fetches) == 0 ]] || fail "the differential's run failed: $(<"${here}/said")"
[[ $(copies) == 2 ]] || fail "after a differential the keeper holds $(copies) copies, not two"

# Each file reads back as it is once the keeper brings its copies: the
# changed one out of the differential, the others out of the full, and
# nothing the settings leave out.
asks_back() {
  rm -rf "${here}/back"
  [[ $(ends "${program}" restore "${settings}" "$1" "${here}/back") == 0 ]] || fail "a restore of $1 couldn't be asked for: $(<"${here}/said")"
  [[ $(fetches) == 0 ]] || fail "the run that brings the copies for $1 failed: $(<"${here}/said")"
}
read_back() {
  asks_back "$1"
  cmp -s "${home}/$1" "${here}/back/$1" || fail "$1 read back other than it is: $(<"${here}/said")"
  "${program}" status "${settings}" | grep -q "read $1 out of .*$2" || fail "$1 was read out of another copy than the $2 one: $("${program}" status "${settings}")"
}
read_back Documents/deep/letter.txt -on-
read_back note.txt -full
read_back .keys/id -full
read_back .browser/Bookmarks -full
for kept_out in .browser/Cache/blob checkouts/code big/film; do
  asks_back "${kept_out}"
  [[ ! -e ${here}/back ]] || fail "${kept_out} is in a copy, though the settings leave it out"
  "${program}" status "${settings}" | grep -q "no kept copy" || fail "status doesn't say no copy holds ${kept_out}"
done

# A newer differential replaces the older, which goes only then.
days_pass 2
first=$(find "${far}" -name '*-on-*.age')
# A copy is named for the second it was made in, and only the counted
# times were set back, so the next one waits for a second of its own.
sleep 1
echo "another picture" >"${home}/Pictures/two.jpg"
echo "the note, written again" >"${home}/note.txt"
[[ $(fetches) == 0 ]] || fail "the second differential's run failed: $(<"${here}/said")"
[[ $(copies) == 2 && ! -e ${first} ]] || fail "the older differential is still there, or more went than it: $(ls "${far}")"
read_back Pictures/two.jpg -on-
read_back note.txt -on-
read_back Documents/deep/letter.txt -on-
read_back .keys/id -full

# A copy laid with the keeper by another hand, sealed to the same key
# under a kept copy's name, is refused: by a restore, which opens none
# of it, its sum not being the signed one, and by the next ask, which
# names it and fails the check.
newest=$(find "${far}" -name '*-on-*.age')
cp "${newest}" "${here}/true-copy"
mkdir "${here}/forged"
echo "another hand's letter" >"${here}/forged/letter.txt"
tar --create --file=- --directory="${here}/forged" letter.txt | zstd -q |
  age --encrypt --recipient "$(age-keygen -y "${here}/identity")" >"${newest}"
rm -rf "${here}/back"
[[ $(ends "${program}" restore "${settings}" letter.txt "${here}/back") == 0 ]] || fail "a restore couldn't be asked for: $(<"${here}/said")"
[[ $(fetches) == 1 ]] || fail "a run over a forged copy didn't fail: $(<"${here}/said")"
grep -q "changed or removed" "${here}/said" || fail "the run didn't name the copy that changed: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed over a forged copy"
# The copy brought as the keeper would bring it, past the ask that names it.
[[ $(SSH_ORIGINAL_COMMAND="bring ${newest##*/}" "${program}" serve "${settings}" <"${newest}" 2>"${here}/said") == next ]] ||
  fail "a forged copy was read: $(<"${here}/said")"
grep -q "not as it was sent; nothing of it is opened" "${here}/said" || fail "the restore opened a forged copy, or didn't say why it is refused: $(<"${here}/said")"
[[ ! -e ${here}/back && ! -e ${here}/back.part ]] || fail "a forged copy's file was left unpacked"
[[ ! -e ${here}/state/brought.part ]] || fail "a forged copy was left in the state folder"
cp "${here}/true-copy" "${newest}"
[[ $(fetches) == 0 ]] || fail "the run after the true copy was put back failed: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check still fails with the true copy back: $(<"${here}/said")"

# A copy a week past, the keeper fetching none, fails the check, and a
# silent machine still only stands the keeper down.
days_pass 8
touch "${here}/silent"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "a stale copy didn't fail the check: $(<"${here}/said")"
[[ $(fetches) == 75 ]] || fail "a run with the machine silent ended otherwise than 75: $(<"${here}/said")"
rm "${here}/silent"

# A month on a new full replaces everything, and it still reads back.
days_pass 30
[[ $(fetches) == 0 ]] || fail "the second full's run failed: $(<"${here}/said")"
[[ $(copies) == 1 && ! -e ${full} ]] || fail "after a second full the keeper holds more than it: $(ls "${far}")"
read_back Documents/deep/letter.txt -full

# A line in either list of what is kept that no run wrote reaches no
# shell, and neither does an ask in words of another's.
for list in "${here}/state/kept.jsonl" "${far}/kept.jsonl"; do
  cp "${list}" "${here}/true-kept"
  tail -n 1 "${here}/true-kept" | jq -c '.name = "a-machine-x.tar.zst.age; touch laid-by-another"' >>"${list}"
  [[ $(fetches) == 1 ]] || fail "a run went on over a line of ${list} no run wrote: $(<"${here}/said")"
  cp "${here}/true-kept" "${list}"
done
[[ $(ends "${program}" status "${settings}") == 0 ]] || fail "status fails over the lists put right: $(<"${here}/said")"
for words in "fetch x.tar.zst.age; touch laid-by-another" "owed; touch laid-by-another" "sh" ""; do
  [[ $(SSH_ORIGINAL_COMMAND=${words} ends "${program}" serve "${settings}") == 64 ]] || fail "serve answered '${words}': $(<"${here}/said")"
done
[[ $(echo "have x.tar.zst.age; touch laid-by-another 1 0" | SSH_ORIGINAL_COMMAND=owed ends "${program}" serve "${settings}") == 64 ]] ||
  fail "serve took a line of what is held that isn't the keeper's: $(<"${here}/said")"
[[ -z $(find "${here}" . -name 'laid-by-another*') ]] || fail "words of another's were run"

# A machine that lost its own list, as one installed anew on another
# drive, counts none of what the keeper holds, and those are the only
# copies there are: it makes no copy, so the keeper removes none, and
# its check fails until the list is back or the copies are set aside.
only=$(find "${far}" -name '*-full.tar.zst.age')
mv "${here}/state" "${here}/state-lost"
[[ $(fetches) == 1 ]] || fail "a run went on with a machine that lost its list: $(<"${here}/said")"
grep -q "counts none" "${here}/said" || fail "the machine didn't say it counts none of what is kept: $(<"${here}/said")"
[[ $(copies) == 1 && -e ${only} ]] || fail "a machine that lost its list changed what the keeper holds: $(ls "${far}")"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed on a machine that lost its list"
rm -rf "${here}/state"
mv "${here}/state-lost" "${here}/state"
[[ $(fetches) == 0 && $(copies) == 1 ]] || fail "the run after the list came back failed: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check still fails with the list back: $(<"${here}/said")"

# Roots past a full copy's bound are not sent.
settings_with 100
days_pass 2
[[ $(fetches) == 1 ]] || fail "roots past the full's bound were sent: $(<"${here}/said")"
[[ $(copies) == 1 ]] || fail "a refused copy changed what the keeper holds"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed with roots past the bound"

echo "reads-back-what-it-sealed: every case holds"
