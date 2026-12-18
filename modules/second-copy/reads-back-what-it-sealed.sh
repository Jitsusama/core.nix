# shellcheck shell=bash
# shellcheck disable=SC2310,SC2312 # each is a test: a command that fails gives what fails its comparison.
# reads-back-what-it-sealed: second-copy-keep run whole against second-copy
# serve, through a stand-in for ssh that hands the keeper's words to serve
# as sshd does, with keys made here. A full copy is fetched sealed and
# signed, a day later a differential, a file reads back out of each byte
# for byte once a restore is asked and the keeper brings its copies, a
# restore that names no path reads all the newest copy holds in one run
# of the keeper's, the full and its differential over it, with a folder
# renamed since the full under its new name, a file under two names one
# file under both, what was removed since gone and a read-only folder
# taking what moved in it, into a folder of the account's alone, the
# lines the keeper's note gives open the same by hand whatever TAPE
# names, a run puts an older keeper's note right and is stopped by none
# it can't write, the
# older differential goes only once a newer is counted, a folder past a
# root's bound is taken apart as far down as the settings say, so it is
# carried less only what is itself past the bound, however that is
# spelled and under however many names it lies, an old file moved into
# it since the full is held, in a folder the copy left out or onto a
# name it left out, status names what the newest copy carried and left
# out with the bytes of each, the keeper is told no name of the home,
# not of those, nor what tar couldn't read, nor a restore's path, a full
# is made anew once the roots are chosen otherwise, so a file the
# settings newly bring in is held, a count stopped part way goes on, no
# root is dropped whose total tar says in words it can't read, a
# forged copy is refused by both ends, held for no full and opened
# over none, a restore of everything waits where a copy came short or
# changed as it lay, a copy signed by
# another key is not kept, a call rests the copy and a silent machine
# stands the keeper down, a stale copy fails the check, a line of either
# list no run wrote and an ask in other words reach no shell, a machine
# that lost its own list makes and removes nothing, and roots too large
# or a keeper with no room get nothing.
#   bash reads-back-what-it-sealed.sh SECOND_COPY SECOND_COPY_KEEP
set -euo pipefail

program=$1
keeper=$2
here=$(mktemp -d)
home=${here}/home
far=${here}/far
# Where a restore reads into, named with a mark tar reads as an
# escape's, and how such a folder goes, a read-only one in it too.
back=${here}/'read\back'
gone() {
  [[ ! -d $1 ]] || find "$1" -type d -exec chmod u+rwx {} +
  rm -rf "$1"
}
mkdir -p "${home}/Documents/deep" "${home}/Pictures/fixed" "${home}/big" "${home}/checkouts/stash" \
  "${home}/.keys" "${home}/.browser/Cache" "${home}/mixed/within/deep" "${home}/mixed/within/Cache"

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
# With rights of its own, whatever mask this runs under.
chmod 644 "${home}/note.txt"
echo "a note named with a mark tar reads as an escape" >"${home}/notes\\today"
echo "a picture" >"${home}/Pictures/one.jpg"
# A carried file under two names, one removed once a full is made, and
# a folder renamed then from one carried place to another, no word in it
# changed: no differential holds its file, only that it was renamed.
ln "${home}/Pictures/one.jpg" "${home}/Pictures/one-again.jpg"
echo "a picture removed since the full" >"${home}/Pictures/blurred.jpg"
mkdir "${home}/Documents/pages"
echo "a page, in a folder renamed since the full" >"${home}/Documents/pages/first.txt"
# And a folder the account can't write, as a home holds, in which a
# file is replaced once a full is made.
echo "in a read-only folder, and removed since the full" >"${home}/Pictures/fixed/was.txt"
chmod 555 "${home}/Pictures/fixed"
echo "a key" >"${home}/.keys/id"
echo "fetched again" >"${home}/.browser/Cache/blob"
echo "a bookmark" >"${home}/.browser/Bookmarks"
# Left out by a pattern at first, and brought in by the settings later,
# no word of it having changed.
echo "a draft" >"${home}/.browser/Draft"
echo "held by a remote" >"${home}/checkouts/code"
# A folder the settings leave out, moved into one that is taken apart
# once a full is made: the files in it are older than that full.
echo "old, in a folder moved since the full" >"${home}/checkouts/stash/old.txt"
head -c 300000 /dev/urandom >"${home}/checkouts/stash/large"
# And a file as old, moved since the full onto the name of one that
# full left out.
echo "old, and under the bound" >"${home}/checkouts/older"
# Files past a root's bound: at the top of the home, and in a folder
# under two names, which tar writes whole once, so the folder weighs
# less than the two of them.
head -c 300000 /dev/urandom >"${home}/film"
head -c 300000 /dev/urandom >"${home}/big/film"
ln "${home}/big/film" "${home}/big/film-again"
# A folder past a root's bound that holds small things beside large ones,
# one, two and three folders down.
echo "small, beside something large" >"${home}/mixed/small.txt"
echo "small, and hidden" >"${home}/mixed/.hidden"
echo "small, its name over two lines" >"${home}/mixed/odd"$'\n'"name"
echo "small, two folders down" >"${home}/mixed/within/small.txt"
echo "small, three folders down" >"${home}/mixed/within/deep/small.txt"
echo "fetched again, two folders down" >"${home}/mixed/within/Cache/blob"
for large in mixed mixed/within mixed/within/deep; do
  head -c 300000 /dev/urandom >"${home}/${large}/large"
done
# And large ones named in marks tar reads as its own: a pattern's, which
# would leave out the small files beside it, an escape's, and the end of
# a line.
head -c 300000 /dev/urandom >"${home}/mixed/s*"
head -c 300000 /dev/urandom >"${home}/mixed/a\\nb"
head -c 300000 /dev/urandom >"${home}/mixed/within/two"$'\n'"lines"
# tar keeps the time of its list to the second, and copies again whatever
# was written within that second, so the files age past one before a copy.
sleep 2

settings=${here}/settings.json
# The machine's settings, with a full copy's bound, how far down a
# folder past a root's bound is taken apart, and what else the patterns
# leave out. One folder is a root by its name, spelled with a slash at
# its end, which tar takes as the folder and names its entries without.
settings_with() {
  jq -n --arg here "${here}" --arg recipient "$(age-keygen -y "${here}/identity")" \
    --arg signer "$(cut -d' ' -f1,2 "${here}/signer.pub")" --argjson full_most "$1" \
    --argjson root_depth "${2:-2}" --argjson also "${3:-[\".browser/Draft\"]}" '{
      home: ($here + "/home"), state: ($here + "/state"), machine: "a-machine",
      keeper: "its-keeper", bounds: [],
      roots: [".keys", ".browser", ".gone", "mixed/"], plain: true,
      leaveOut: ["checkouts", "mixed"],
      without: ([".browser/Cache", "mixed/within/Cache"] + $also),
      rootMost: 200000, rootDepth: $root_depth, fullMost: $full_most, writesMost: 1000000,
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
# machine says how much it left out and no name of it: the keeper reads
# what is said, and may be unable to read the copy.
[[ $(fetches) == 0 ]] || fail "the first run failed: $(<"${here}/said")"
[[ $(copies) == 1 ]] || fail "the first run left $(copies) copies with the keeper, not one"
full=$(find "${far}" -name '*-full.tar.zst.age')
[[ -n ${full} && -s ${full}.sig ]] || fail "the full copy or its signature is missing: $(ls "${far}")"
! grep -q "a letter kept nowhere else" "${full}" || fail "the full copy holds a file's words unsealed"
grep -q "left out 9 entries past a root's bound of 200000, 2706432 bytes in all, which status on a-machine names once its-keeper holds the copy" "${here}/said" ||
  fail "the run didn't say how much it left out past a root's bound: $(<"${here}/said")"
for told in film large lines 's*' 'a\nb'; do
  ! grep -qF -- "${told}" "${here}/said" || fail "the run told the keeper a name of what it left out: $(<"${here}/said")"
done

# Status names what that copy carried and what it left out, each with
# its bytes as tar writes it: a folder past a root's bound is taken
# apart two folders down and carried less what is past the bound there,
# a file past it is left out, a folder past it two down is left out
# whole, and what the settings leave out is neither.
said_of_it() { "${program}" status "${settings}"; }
says() { grep -qxF -- "$1" <<<"$(said_of_it)"; }
says "The newest copy carried 8 roots of 19456 bytes in all, each as tar writes it less what is left out of it, before it is packed and sealed:" ||
  fail "status doesn't count the roots the copy carried and their bytes: $(said_of_it)"
for carried in "Documents (3584 bytes)" "note.txt (1024 bytes)" 'notes\today (1024 bytes)' \
  ".keys (1536 bytes)" ".browser (1536 bytes)" "Pictures (5120 bytes)" "big (512 bytes)" \
  "mixed (5120 bytes)"; do
  says "  ${carried}" || fail "status doesn't name ${carried} among what the copy carried: $(said_of_it)"
done
says "Left out of the newest copy, each past a root's bound of 200000 bytes; a folder past it is taken apart 2 deep and no further:" ||
  fail "status doesn't say what was left out, or how far down a folder is taken apart: $(said_of_it)"
for left_out in "film (300544 bytes)" "big/film (300544 bytes)" "big/film-again (300544 bytes)" \
  "mixed/large (300544 bytes)" "mixed/s* (300544 bytes)" 'mixed/a\nb (300544 bytes)' \
  "mixed/within/large (300544 bytes)" "mixed/within/two?lines (300544 bytes)" \
  "mixed/within/deep (302080 bytes)"; do
  says "  ${left_out}" || fail "status doesn't name ${left_out} among what was left out: $(said_of_it)"
done
! grep -qE "^  (mixed/within|mixed/within/Cache|mixed/small.txt|checkouts|\.browser/Draft) \(" <<<"$(said_of_it)" ||
  fail "status names a folder taken apart further, a file under the bound or what the settings leave out: $(said_of_it)"
[[ -e ${far}/HOW-TO-OPEN.txt ]] || fail "no note beside the copies says how to open one"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check failed with a copy kept as sent: $(<"${here}/said")"

# The same day nothing more is owed.
[[ $(fetches) == 0 && $(copies) == 1 ]] || fail "a second run the same day fetched a copy or failed: $(<"${here}/said")"

# A day on, with a file changed, a folder moved into one that is taken
# apart, an old file moved onto the name of one the full left out, a
# folder renamed from one carried place to another and a file removed,
# a differential joins the full.
days_pass 2
echo "a letter, written again" >"${home}/Documents/deep/letter.txt"
mv "${home}/Documents/pages" "${home}/Pictures/pages"
rm "${home}/Pictures/blurred.jpg"
chmod 755 "${home}/Pictures/fixed"
rm "${home}/Pictures/fixed/was.txt"
echo "in a read-only folder, and new since the full" >"${home}/Pictures/fixed/is.txt"
chmod 555 "${home}/Pictures/fixed"
mv "${home}/checkouts/stash" "${home}/mixed/stash"
mv "${home}/checkouts/older" "${home}/mixed/large"
[[ $(fetches) == 0 ]] || fail "the differential's run failed: $(<"${here}/said")"
[[ $(copies) == 2 ]] || fail "after a differential the keeper holds $(copies) copies, not two"
says "  mixed/stash/large (300544 bytes)" ||
  fail "status doesn't name what is past the bound in a folder moved since the full: $(said_of_it)"
! says "  mixed/large (300544 bytes)" || fail "status names a file left out that is now under the bound: $(said_of_it)"

# Each file reads back as it is once the keeper brings its copies: the
# changed one out of the differential, and with it the files that moved
# unchanged, which no differential holds where tar is handed them by
# name; the others out of the full, and nothing the settings leave out.
# The keeper is told no path a restore asks for.
asks_back() {
  gone "${back}"
  [[ $(ends "${program}" restore "${settings}" "$1" "${back}") == 0 ]] || fail "a restore of $1 couldn't be asked for: $(<"${here}/said")"
  [[ $(fetches) == 0 ]] || fail "the run that brings the copies for $1 failed: $(<"${here}/said")"
  ! grep -qF -- "${1%%$'\n'*}" "${here}/said" || fail "the keeper was told the path a restore asked for: $(<"${here}/said")"
}
read_back() {
  asks_back "$1"
  cmp -s "${home}/$1" "${back}/$1" || fail "$1 read back other than it is: $(<"${here}/said")"
  [[ $(said_of_it) == *"read $1 out of "*"$2"* ]] || fail "$1 was read out of another copy than the $2 one: $(said_of_it)"
}
read_back Documents/deep/letter.txt -on-
read_back mixed/stash/old.txt -on-
read_back mixed/large -on-
read_back 'notes\today' -full
read_back note.txt -full
read_back .keys/id -full
read_back .browser/Bookmarks -full
read_back mixed/small.txt -full
read_back mixed/.hidden -full
read_back mixed/within/small.txt -full
read_back "mixed/odd"$'\n'"name" -full
left_out=(.browser/Cache/blob .browser/Draft checkouts/code film big/film big/film-again
  "mixed/s*" 'mixed/a\nb' mixed/within/large "mixed/within/two"$'\n'"lines"
  mixed/within/deep/small.txt mixed/within/Cache/blob mixed/stash/large)
for kept_out in "${left_out[@]}"; do
  asks_back "${kept_out}"
  [[ ! -e ${back} ]] || fail "${kept_out} is in a copy, though the settings leave it out"
  "${program}" status "${settings}" | grep -q "no kept copy" || fail "status doesn't say no copy holds ${kept_out}"
done

# A restore that names no path reads all the newest copy holds in one
# run of the keeper's, which brings the differential before its full:
# it is held until the full comes, and unpacked over it. The keeper is
# told nothing of the home, nor the folder read into.
everything_back() {
  gone "${back}"
  [[ $(ends "${program}" restore "${settings}" "${back}") == 0 ]] || fail "a restore of everything couldn't be asked for: $(<"${here}/said")"
  says "A restore of all the newest copy holds waits for its-keeper to bring its copies." ||
    fail "status doesn't say a restore of everything waits: $(said_of_it)"
}
# Every file in the folder $1 is the home's own, byte for byte, and no
# file the copies leave out is there.
is_the_home() {
  local file
  while IFS= read -r -d '' file; do
    cmp -s "${home}/${file}" "$1/${file}" || fail "${file} was read back other than it is in the home"
  done < <(cd "$1" && find . -type f -print0)
  for file in "${left_out[@]}"; do
    [[ ! -e $1/${file} ]] || fail "${file} was read back, though the settings leave it out"
  done
}
everything_back
[[ $(fetches) == 0 ]] || fail "the run that brings the copies for everything failed: $(<"${here}/said")"
[[ $(grep -c "a-machine read what its restore asked for out of a-machine-.*-full.tar.zst.age$" "${here}/said") == 1 ]] ||
  fail "the keeper's one run didn't end on the full everything was read out of: $(<"${here}/said")"
! grep -qF -e "${back}" -e Documents -e letter "${here}/said" || fail "the keeper was told of the home, or where a restore reads into: $(<"${here}/said")"
[[ $(said_of_it) == *"The last restore: read all of a-machine-"*"-full.tar.zst.age, and a-machine-"*"-on-"*".tar.zst.age over it, into ${back}."* ]] ||
  fail "status doesn't say everything was read out of the full and the differential over it: $(said_of_it)"
is_the_home "${back}"
# Into a folder of the account's alone, wherever it was asked into:
# what is read lay under a home no other account reads.
[[ $(stat -c %a "${back}") == 700 ]] || fail "everything was read into a folder other accounts can read: $(stat -c %a "${back}")"
# What changed or came since the full is as the differential holds it,
# and the rest as the full does, a name over two lines among them.
for whole in Documents/deep/letter.txt mixed/stash/old.txt mixed/large 'notes\today' note.txt .keys/id \
  .browser/Bookmarks mixed/small.txt mixed/.hidden mixed/within/small.txt "mixed/odd"$'\n'"name" \
  Pictures/one.jpg Pictures/one-again.jpg Pictures/pages/first.txt Pictures/fixed/is.txt; do
  [[ -f ${back}/${whole} ]] || fail "${whole} is not among everything read back: $(find "${back}")"
done
# The folder renamed since the full is under its new name alone, though
# no differential holds its file; the file under two names is one file
# under both; and the file removed since the full is gone.
[[ ! -e ${back}/Documents/pages ]] || fail "a folder renamed since the full was read back under its older name"
[[ ${back}/Pictures/one.jpg -ef ${back}/Pictures/one-again.jpg ]] ||
  fail "a file under two names was read back as two files"
[[ ! -e ${back}/Pictures/blurred.jpg ]] || fail "a file removed since the full was read back"
# The folder the full left read-only took what moved in it since, and
# is read-only again.
[[ ! -e ${back}/Pictures/fixed/was.txt && $(stat -c %a "${back}/Pictures/fixed") == 555 ]] ||
  fail "a read-only folder didn't take what moved in it, or isn't read-only now: $(ls -la "${back}/Pictures/fixed")"
[[ ! -e ${back}.part && ! -e ${here}/state/held.part && ! -e ${here}/state/brought.part ]] ||
  fail "a restore of everything left a copy in the state folder, or a folder half read"

# The lines the keeper's note gives open the same by hand, the full and
# then the differential, with the folders the full left read-only made
# to take what moved in them between the two, and read the copy they are
# piped where TAPE names a tape that isn't there, which a tar given no
# file would read. The note says the folder is to be new and empty,
# since tar removes from it what a copy doesn't hold.
by_hand() {
  local line copy=far/${1##*/}
  line=$(sed -n '/^  age --decrypt/,/--directory INTO$/p' "${far}/HOW-TO-OPEN.txt")
  [[ -n ${line} ]] || fail "the keeper's note gives no line to open a copy by: $(<"${far}/HOW-TO-OPEN.txt")"
  line=${line/IDENTITY/identity}
  line=${line/NAME/${copy}}
  line=${line/INTO/by-hand}
  (cd "${here}" && TAPE=${here}/no-tape "${BASH}" -c "${line}") >"${here}/said" 2>&1 ||
    fail "the line the keeper's note gives doesn't open ${1##*/}: ${line}: $(<"${here}/said")"
}
grep -q "a new, empty folder INTO, never one that holds files" "${far}/HOW-TO-OPEN.txt" ||
  fail "the keeper's note doesn't say a copy is opened into an empty folder: $(<"${far}/HOW-TO-OPEN.txt")"
mkdir "${here}/by-hand"
by_hand "${full}"
between=$(sed -n 's/^  find INTO /find by-hand /p' "${far}/HOW-TO-OPEN.txt")
[[ -n ${between} ]] || fail "the keeper's note gives no line for the folders a full left read-only: $(<"${far}/HOW-TO-OPEN.txt")"
(cd "${here}" && "${BASH}" -c "${between}") || fail "the line the keeper's note gives between two copies failed: ${between}"
by_hand "$(find "${far}" -name '*-on-*.age')"
diff -r "${back}" "${here}/by-hand" >"${here}/said" 2>&1 ||
  fail "the lines the keeper's note gives open other than a restore of everything reads: $(<"${here}/said")"

# A path is as a copy holds it, from the home down, and a folder to read
# into is from the root down: a restore asked for otherwise waits on
# nothing.
for asked in "" "${home}/note.txt ${here}/back-2" "note.txt back-2" "note.txt ${here}/back-2 more" "${back}"; do
  # shellcheck disable=SC2086 # each word of it is one the restore is asked with.
  [[ $(ends "${program}" restore "${settings}" ${asked}) == 64 ]] || fail "a restore asked with '${asked}' didn't end 64: $(<"${here}/said")"
  [[ $(said_of_it) != *"waits for"* ]] || fail "a restore asked with '${asked}' waits: $(said_of_it)"
done

# A newer differential replaces the older, which goes only then.
days_pass 2
first=$(find "${far}" -name '*-on-*.age')
# A copy is named for the second it was made in, and only the counted
# times were set back, so the next one waits for a second of its own.
sleep 1
echo "another picture" >"${home}/Pictures/two.jpg"
echo "the note, written again" >"${home}/note.txt"
# And the top of a home can hold more roots than a reader wants a line
# each of: 45 more here, so 53, of which status names the 40 largest and
# sums the rest.
for more in $(seq 45); do
  echo "one of many" >"${home}/many-${more}"
done
[[ $(fetches) == 0 ]] || fail "the second differential's run failed: $(<"${here}/said")"
[[ $(copies) == 2 && ! -e ${first} ]] || fail "the older differential is still there, or more went than it: $(ls "${far}")"
says "The newest copy carried 53 roots of 68096 bytes in all, each as tar writes it less what is left out of it, before it is packed and sealed:" ||
  fail "status doesn't count the roots of a home that holds many: $(said_of_it)"
says "  and 13 smaller, of 12800 bytes between them" || fail "status doesn't sum the roots past the 40 it names: $(said_of_it)"
[[ $(grep -c '^  .* ([0-9]* bytes)$' <<<"$(said_of_it)") == 49 ]] ||
  fail "status names other than the 40 largest roots carried and the 9 left out: $(said_of_it)"
read_back many-45 -on-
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
# Longer than any true copy here, so that it is a copy come whole and
# not one come short.
head -c 30000 /dev/urandom >"${here}/forged/padding"
tar --create --file=- --directory="${here}/forged" letter.txt padding | zstd -q |
  age --encrypt --recipient "$(age-keygen -y "${here}/identity")" >"${newest}"
gone "${back}"
[[ $(ends "${program}" restore "${settings}" letter.txt "${back}") == 0 ]] || fail "a restore couldn't be asked for: $(<"${here}/said")"
[[ $(fetches) == 1 ]] || fail "a run over a forged copy didn't fail: $(<"${here}/said")"
grep -q "changed or removed" "${here}/said" || fail "the run didn't name the copy that changed: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed over a forged copy"
# The copy brought as the keeper would bring it, past the ask that names it.
[[ $(SSH_ORIGINAL_COMMAND="bring ${newest##*/}" "${program}" serve "${settings}" <"${newest}" 2>"${here}/said") == next ]] ||
  fail "a forged copy was read: $(<"${here}/said")"
grep -q "not as it was sent; nothing of it is opened" "${here}/said" || fail "the restore opened a forged copy, or didn't say why it is refused: $(<"${here}/said")"
[[ ! -e ${back} && ! -e ${back}.part ]] || fail "a forged copy's file was left unpacked"
[[ ! -e ${here}/state/brought.part ]] || fail "a forged copy was left in the state folder"

# A restore of everything tells a copy that is wrong from a line that
# went wrong. The copy in the file $1 is brought as the keeper would
# bring it, under its own name or the kept one $2.
brings() {
  local name=${2:-$1}
  SSH_ORIGINAL_COMMAND="bring ${name##*/}" "${program}" serve "${settings}" <"$1" 2>"${here}/said"
}
# Nothing of a restore is left but its ask: no folder, whole or half
# read, and no copy in the state folder but the differential held.
nothing_read() {
  [[ ! -e ${back} && ! -e ${back}.part && ! -e ${here}/state/brought.part ]] ||
    fail "$1 left a folder read into, or a copy in the state folder"
}
waits() {
  nothing_read "$1"
  says "A restore of all the newest copy holds waits for its-keeper to bring its copies." ||
    fail "the restore doesn't wait after $1: $(said_of_it)"
}
held_now() {
  [[ $(brings "${here}/true-copy" "${newest}") == next && -s ${here}/state/held.part ]] ||
    fail "a differential as it was sent isn't held for its full: $(<"${here}/said")"
}
cp "${newest}" "${here}/forged-copy"
head -c 100 "${full}" >"${here}/short-full"
head -c 100 "${here}/true-copy" >"${here}/short-copy"

# A forged differential, brought whole, is not held for its full, which
# is then read alone, and the restore says so.
everything_back
[[ $(brings "${newest}") == next ]] || fail "a forged differential wasn't passed by: $(<"${here}/said")"
grep -q "not as it was sent; nothing of it is opened" "${here}/said" || fail "a restore of everything didn't say why a forged copy is refused: $(<"${here}/said")"
[[ ! -e ${here}/state/held.part ]] || fail "a forged differential is held for its full"
[[ $(umask 022 && brings "${full}") == restored ]] || fail "the full wasn't read with its differential forged: $(<"${here}/said")"
[[ $(said_of_it) == *"-full.tar.zst.age into ${back}, and nothing that moved since it was made: ${newest##*/}, the differential on it, was not brought as it was sent."* ]] ||
  fail "status doesn't say the full was read alone, its differential forged: $(said_of_it)"
cmp -s "${home}/.keys/id" "${back}/.keys/id" || fail "the full wasn't read whole, its differential forged"
# Into a folder of the account's alone here too, where the machine's
# end ran under a mask that lets other accounts read what it makes,
# as a login's does, and not under the keeper's.
[[ $(stat -c %a "${back}") == 700 ]] ||
  fail "a restore under a mask that lets others read made a folder they can read: $(stat -c %a "${back}")"
[[ ! -e ${back}/letter.txt && ! -e ${back}/Pictures/two.jpg ]] || fail "a forged differential was opened over its full"

# One held as it was sent that another hand changed as it lay is opened
# over no full: the full is passed by and the restore waits, and reads
# both once they are brought again.
everything_back
held_now
cp "${here}/forged-copy" "${here}/state/held.part"
[[ $(brings "${full}") == next ]] || fail "a full was read with its differential changed as it lay: $(<"${here}/said")"
waits "a differential changed as it lay"
[[ ! -e ${here}/state/held.part ]] || fail "a differential changed as it lay is still held"

# So it waits where the line dropped as a copy was brought, which says
# nothing of the copy the keeper holds: the differential come short is
# not held and not counted wrong, so the full after it is passed by,
# and a full come short ends nothing.
[[ $(brings "${here}/short-copy" "${newest}") == next && ! -e ${here}/state/held.part ]] ||
  fail "a differential that came short is held: $(<"${here}/said")"
grep -q "came short as its-keeper brought it, 100 bytes of" "${here}/said" || fail "the machine didn't say a copy came short: $(<"${here}/said")"
[[ $(brings "${full}") == next ]] || fail "a full was read alone after its differential came short: $(<"${here}/said")"
waits "a differential that came short"
held_now
[[ $(brings "${here}/short-full" "${full}") == next ]] || fail "a full that came short ended the restore: $(<"${here}/said")"
waits "a full that came short"

# Asked for again with a differential held, as while the keeper's run is
# between it and its full, the restore keeps it. And where the folder
# asked into is there by the time the full is read, nothing is read
# over it and nothing half read is left, a read-only folder in it or
# not.
everything_back
[[ -s ${here}/state/held.part ]] || fail "a restore asked for again let go the differential held for its full"
mkdir "${back}"
[[ $(brings "${full}") == none && -z $(ls -A "${back}") && ! -e ${back}.part ]] ||
  fail "a full was read over a folder that is there, or left half read: $(<"${here}/said")"
[[ $(said_of_it) == *"the folder the restore reads into is there now"* ]] || fail "status doesn't say the folder was there: $(said_of_it)"

# A full that came whole and is another hand's ends the restore with
# nothing read, the differential held for it gone with it.
everything_back
held_now
[[ $(brings "${here}/forged-copy" "${full}") == none ]] || fail "a forged full was read, or the restore goes on: $(<"${here}/said")"
nothing_read "a forged full"
[[ ! -e ${here}/state/held.part ]] || fail "a differential is still held for a full that was refused"
[[ $(said_of_it) == *"The last restore: nothing was read into ${back}: "*"-full.tar.zst.age as its-keeper brought it is not as it was sent"* ]] ||
  fail "status doesn't say why nothing was read out of a forged full: $(said_of_it)"

# And the keeper's own run, the true copy back with it, reads both.
everything_back
cp "${here}/true-copy" "${newest}"
[[ $(fetches) == 0 ]] || fail "the run after the true copy was put back failed: $(<"${here}/said")"
[[ $(said_of_it) == *"-on-"*".tar.zst.age over it, into ${back}."* && -f ${back}/Pictures/two.jpg ]] ||
  fail "the run after the true copy was put back didn't read everything: $(said_of_it)"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check still fails with the true copy back: $(<"${here}/said")"

# A copy a week past, the keeper fetching none, fails the check, and a
# silent machine still only stands the keeper down: a run that still
# puts right the note an older keeper laid beside the copies, which is
# read on the day the machine no longer answers.
days_pass 8
touch "${here}/silent"
echo "an older keeper's note" >"${far}/HOW-TO-OPEN.txt"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "a stale copy didn't fail the check: $(<"${here}/said")"
[[ $(fetches) == 75 ]] || fail "a run with the machine silent ended otherwise than 75: $(<"${here}/said")"
grep -qF -- "tar --extract --file=- " "${far}/HOW-TO-OPEN.txt" ||
  fail "a run with the machine silent left an older keeper's note as it was: $(<"${far}/HOW-TO-OPEN.txt")"
# A note that can't be written, as in a folder with no room, is said
# and stops no run, and the note that was there stays whole.
echo "an older keeper's note" >"${far}/HOW-TO-OPEN.txt"
mkdir "${far}/HOW-TO-OPEN.txt.new"
[[ $(fetches) == 75 ]] || fail "a run that couldn't write its note ended otherwise than 75: $(<"${here}/said")"
grep -q "couldn't be written" "${here}/said" || fail "a run didn't say it couldn't write its note: $(<"${here}/said")"
[[ $(<"${far}/HOW-TO-OPEN.txt") == "an older keeper's note" ]] || fail "a note that couldn't be written whole was written in part"
rm -r "${far}/HOW-TO-OPEN.txt.new"
rm "${here}/silent"

# A month on a new full replaces everything, and it still reads back.
days_pass 30
[[ $(fetches) == 0 ]] || fail "the second full's run failed: $(<"${here}/said")"
[[ $(copies) == 1 && ! -e ${full} ]] || fail "after a second full the keeper holds more than it: $(ls "${far}")"
read_back Documents/deep/letter.txt -full
# And all of it does, out of a full that has no differential yet, each
# file with the rights it had, though the keeper's mask, which the
# machine's end runs under here, would take some.
everything_back
[[ $(fetches) == 0 ]] || fail "the run that brings a full alone for everything failed: $(<"${here}/said")"
[[ $(stat -c %a "${back}/note.txt") == 644 ]] || fail "a file was read back with other rights than it had: $(stat -c %a "${back}/note.txt")"
[[ $(said_of_it) == *"The last restore: read all of a-machine-"*"-full.tar.zst.age into ${back}."* ]] ||
  fail "status doesn't say everything was read out of a full that has no differential: $(said_of_it)"
is_the_home "${back}"
[[ -f ${back}/many-45 && -f ${back}/Pictures/pages/first.txt ]] ||
  fail "a full alone wasn't read whole: $(find "${back}")"

# A count stopped part way, the copy's list and signature laid and the
# copy not yet listed, goes on at the next ask.
tail -n 1 "${here}/state/kept.jsonl" >"${here}/state/pending.json"
: >"${here}/state/kept.jsonl"
[[ $(fetches) == 0 && $(copies) == 1 ]] || fail "a count stopped part way didn't go on at the next ask: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check fails after a count that went on: $(<"${here}/said")"

# A full made by a second-copy from before a copy kept what chose its
# roots, or took along what it carried, as the first one after this
# program replaces that one: status says what that one left out, by no
# bound and no depth it can't know were that copy's, and nothing of what
# it carried. It is not built on, since the files of a folder that is
# taken apart only now, older than that full, would be in neither copy:
# a new full replaces it.
jq -c 'del(.chosen, .rootMost, .rootDepth)' "${here}/state/kept.jsonl" >"${here}/aged"
mv "${here}/aged" "${here}/state/kept.jsonl"
rm "${here}/state/carried"
says "Left out of the newest copy, each past a root's bound:" ||
  fail "status words what an older program's copy left out by a bound that copy never kept: $(said_of_it)"
! grep -q "The newest copy carried" <<<"$(said_of_it)" ||
  fail "status says what a copy carried that took no list of it along: $(said_of_it)"
# The keeper counts each copy once the next ask finds it held, and the
# newest full here is found by its name, which is its time.
newest_full() { find "${far}" -name '*-full.tar.zst.age' | sort | tail -n 1; }
made_anew() {
  local older
  older=$(newest_full)
  days_pass 2
  sleep 1
  [[ $(fetches) == 0 ]] || fail "the run over $1 failed: $(<"${here}/said")"
  grep -q "chosen otherwise" "${here}/said" || fail "the machine didn't say why a full is made anew over $1: $(<"${here}/said")"
  [[ $(copies) == 1 && ! -e ${older} ]] || fail "$1 was built on, not replaced: $(ls "${far}")"
}
made_anew "a full that kept no word of its roots"
says "Left out of the newest copy, each past a root's bound of 200000 bytes; a folder past it is taken apart 2 deep and no further:" ||
  fail "status doesn't word what the new full left out by that full's own bound: $(said_of_it)"

# So is one made with other patterns: a file they no longer leave out,
# not a word of it changed since the full, is in no differential, and
# is held only because a full is made anew.
settings_with 1000000 2 '[]'
made_anew "a full made while a pattern left a file out"
read_back .browser/Draft -full

# A copy owed under one choice of roots is not made under another: the
# ask that made it owed is asked again.
days_pass 2
sleep 1
{
  jq -r '"have \(.name) \(.bytes) \(.sha256)"' "${here}/state/kept.jsonl"
  echo "room 4000000"
} >"${here}/holds"
owed=$(SSH_ORIGINAL_COMMAND=owed "${program}" serve "${settings}" <"${here}/holds" 2>"${here}/said" | sed -n 's/^owed //p')
[[ ${owed} == *-on-* ]] || fail "no differential is owed two days on: $(<"${here}/said")"
settings_with 1000000 0 '[]'
[[ $(SSH_ORIGINAL_COMMAND="fetch ${owed}" ends "${program}" serve "${settings}") == 1 ]] ||
  fail "a copy owed under other settings was made: $(<"${here}/said")"
grep -q "chosen otherwise than when ${owed} was owed" "${here}/said" ||
  fail "the machine didn't say why the copy owed is not made: $(<"${here}/said")"

# And a full is made anew with the roots chosen so: here no folder past
# a root's bound is taken apart, so each is left out whole, and nothing
# in one is held.
made_anew "a full whose roots were chosen otherwise"
says "Left out of the newest copy, each past a root's bound of 200000 bytes; a folder past it is taken apart 0 deep and no further:" ||
  fail "status doesn't say that no folder is taken apart: $(said_of_it)"
says "  big (601600 bytes)" || fail "status doesn't name a root left out whole: $(said_of_it)"
! grep -q "^  mixed/" <<<"$(said_of_it)" || fail "a root was taken apart though the settings say none is: $(said_of_it)"
asks_back mixed/small.txt
[[ ! -e ${back} ]] || fail "mixed/small.txt is in a copy, though its root is left out whole"
read_back Documents/deep/letter.txt -full

# A line in either list of what is kept that no run wrote reaches no
# shell, and neither does an ask in words of another's.
for list in "${here}/state/kept.jsonl" "${far}/kept.jsonl"; do
  cp "${list}" "${here}/true-kept"
  tail -n 1 "${here}/true-kept" | jq -c '.name = "a-machine-x.tar.zst.age; touch laid-by-another"' >>"${list}"
  [[ $(fetches) == 1 ]] || fail "a run went on over a line of ${list} no run wrote: $(<"${here}/said")"
  cp "${here}/true-kept" "${list}"
done
# Nor is a bound no run wrote said by status, which words what a copy
# left out by it, nor a line gone on over that can't be read as one: a
# name that is no string, which no rule for a name's shape can be put to.
cp "${here}/state/kept.jsonl" "${here}/true-kept"
for unwritten in '.rootMost = "a bound of another hand"' '.name = 5'; do
  tail -n 1 "${here}/true-kept" | jq -c "${unwritten}" >>"${here}/state/kept.jsonl"
  [[ $(ends "${program}" status "${settings}") == 1 ]] || fail "status went on over a line where ${unwritten}: $(<"${here}/said")"
  cp "${here}/true-kept" "${here}/state/kept.jsonl"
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

# A folder tar can't open is not dropped from the copy unsaid: the copy
# fails, the keeper is told that tar failed and no name, and the
# machine's own check says what tar couldn't read, until a copy is kept.
# It says the first of them, where tar's last lines are of the others.
mkdir "${home}/locked" "${home}/locked-2" "${home}/locked-3" "${home}/locked-4"
chmod 000 "${home}"/locked*
days_pass 2
sleep 1
[[ $(fetches) == 1 ]] || fail "a copy was made past a folder tar can't open: $(<"${here}/said")"
grep -q "says what tar couldn't read" "${here}/said" || fail "the machine didn't say that tar failed: $(<"${here}/said")"
! grep -q locked "${here}/said" || fail "the machine told the keeper what tar couldn't read: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed with a copy tar failed on"
grep -q "tar said: tar: locked: Cannot open" "${here}/said" || fail "the check didn't say what tar couldn't read first: $(<"${here}/said")"
rmdir "${home}"/locked*
[[ $(fetches) == 0 && $(fetches) == 0 ]] || fail "the runs after the folder went failed: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 0 ]] || fail "the check still fails with a copy kept since: $(<"${here}/said")"

# Where tar says a root's total in words this can't read, as it might
# in an account of another language, no root is dropped as if the
# patterns left it out: each is carried with no bound held to it, and
# the run says how many. The tar here is the machine's own with that
# one line said otherwise, which a shell takes from those before it.
tar() {
  if [[ " $* " == *" --totals "* ]]; then
    command tar "$@" 2>&1 | sed 's/^Total bytes written/Gesamtzahl geschriebener Bytes/' >&2
  else
    command tar "$@"
  fi
}
export -f tar
tar --create --file=/dev/null --totals --directory="${home}" note.txt 2>&1 | grep -q "^Gesamtzahl" ||
  fail "the stand-in for tar says its total as tar does"
days_pass 2
sleep 1
[[ $(fetches) == 0 ]] || fail "the run with totals it can't read failed: $(<"${here}/said")"
unset -f tar
grep -q ": 54 roots couldn't be weighed, so they are carried with no bound held to them" "${here}/said" ||
  fail "the run didn't say how many roots it couldn't weigh: $(<"${here}/said")"
[[ $(fetches) == 0 ]] || fail "the run that counts that copy failed: $(<"${here}/said")"
says "The newest copy carried 54 roots of 0 bytes in all, each as tar writes it less what is left out of it, before it is packed and sealed:" ||
  fail "a root that couldn't be weighed was dropped from the copy: $(said_of_it)"
read_back mixed/small.txt -on-

# Roots past a full copy's bound are not sent: the keeper is told what
# to set and no root's name, and the machine's own check names them.
settings_with 100 0 '[]'
days_pass 2
held=$(copies)
[[ $(fetches) == 1 ]] || fail "roots past the full's bound were sent: $(<"${here}/said")"
[[ $(copies) == "${held}" ]] || fail "a refused copy changed what the keeper holds"
grep -q "raise fullMost, with the keeper's room for it, or say what need not be copied in leaveOut or without" "${here}/said" ||
  fail "the machine didn't say what to set once the roots are past the bound: $(<"${here}/said")"
! grep -qE "Pictures|Documents" "${here}/said" || fail "the machine told the keeper a root's name: $(<"${here}/said")"
[[ $(ends "${program}" check "${settings}") == 1 ]] || fail "the check passed with roots past the bound"
grep -q "The roots, the largest first: .*, Documents (2048 bytes), .keys (1536 bytes), " "${here}/said" ||
  fail "the check didn't name the roots past the bound with the bytes of each: $(<"${here}/said")"

echo "reads-back-what-it-sealed: every case holds"
