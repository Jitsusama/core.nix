# shellcheck shell=bash
# The node's start (node-starts.sh, $1) gives the node, after its own
# words, only the room bar's siblings: one line, each word whole with its
# value's shape, each sibling with the five ssh options, the siblings'
# file once. A file of any other shape, a folder or a fifo in its place
# or a file it can't read it names, once, and starts the node with its
# own words alone (HBZALA 988b1547, 062c5c8c; PUR3W9 113bdf02; 1OGSE7
# 893a1200, 20d140fa). Either way the ways' siblings and the image's five
# ssh options come last, the ways' known hosts beside the bar's in one
# word (KP0L6A 49a6e6a5). Run against a
# stand-in mycelium ($2) that says each word it was given, a line each.
set -o errexit
set -o nounset
set -o pipefail

source=$1
saying=$2
here=${PWD}
fail() {
  echo "the node's start $1" >&2
  [[ -z "${2-}" ]] || printf '%s\n' "$2" >&2
  exit 1
}

mkdir -p said links
echo '{}' >said/declared.json
echo work >said/realm
echo made-test >said/name
echo home >said/from
sed -e "s|^home=/home/mycelium\$|home=${here}/no-home|" \
  -e "s|^links=/home/mycelium/.local/state/mycelium/links\$|links=${here}/links|" \
  -e "s|^peerArgs=/var/lib/room-bar/link/args\$|peerArgs=${here}/args|" "${source}" >start.sh
moved=$(grep -cF -- "${here}" start.sh) || moved=0
[[ "${moved}" == 3 ]] || fail "no longer reads the bar's words from the room bar's own file"
starts=(env -i PATH="${PATH}" XDG_RUNTIME_DIR="${here}" said="${here}/said" kit=/nix/store/kit workerUid=1001
  senses=/nix/store/senses mycelium="${saying}" "${BASH}" start.sh)
# The last of the node's own words, which the image alone says: more
# than the word a refused file may also say, so a refusal that passes
# the bar's words on can't end as the node's own words do.
own=$'--senses\n/nix/store/senses\n--worker-senses\n--way\n/run/mycelium-way/way\n--ways\n/var/lib/mycelium-ways/ways'
# The words that end every start: the ways' siblings and the five ssh
# options, the two known hosts files in one word.
last=$'--ssh-file\n/var/lib/mycelium-ways/ssh-file\n--ssh-option\nIdentityFile=/var/lib/room-bar/link/key'
last+=$'\n--ssh-option\nIdentitiesOnly=yes\n--ssh-option'
last+=$'\nUserKnownHostsFile=/var/lib/room-bar/known_hosts /var/lib/mycelium-ways/known_hosts'
last+=$'\n--ssh-option\nStrictHostKeyChecking=yes\n--ssh-option\nBatchMode=yes'

# With no file, an empty one or one line of blanks, the node is given its
# own words alone, says nothing of the file and lets a mark left before go.
for file in none empty blanks; do
  rm -f args
  [[ "${file}" == none ]] || : >args
  [[ "${file}" != blanks ]] || printf '  \n' >args
  : >mycelium-node.alone
  said=$("${starts[@]}" 2>&1) || fail "ends in error where the room bar's file is ${file}" "${said}"
  [[ "${said}" == *$'\n'"${own}"$'\n'"${last}" ]] || fail "adds a word where the room bar's file is ${file}" "${said}"
  [[ "${said}" != *'mycelium-node: '* ]] || fail "says a word of the room bar's file where it is ${file}" "${said}"
  [[ ! -e mycelium-node.alone ]] || fail "keeps a node given no bar's words marked alone, the file ${file}"
done
rm -f args

# The bar's file saying $2, the node is given each of its siblings after
# its own words, and the last words after them, else failing as $1 says.
takes() {
  local said words want at links=()
  printf '%s\n' "$2" >args
  read -ra words <<<"$2"
  for ((at = 0; at < ${#words[@]}; at += 2)); do
    [[ "${words[at]}" == --ssh-option ]] || links+=("${words[at]}" "${words[at + 1]}")
  done
  said=$("${starts[@]}" 2>&1) || fail "ends in error where it $1" "${said}"
  want=$(printf '%s\n' "${own}" "${links[@]}" "${last}")
  [[ "${said}" == *$'\n'"${want}" ]] || fail "$1" "${said}"
  [[ ! -e mycelium-node.alone ]] || fail "keeps a node that took the bar's words marked alone"
}
# The bar's file as it is, the node is given its own words alone after
# one line naming the file and saying $2, else failing as $1 says.
alone() {
  local said lines
  rm -f mycelium-node.alone
  said=$("${starts[@]}" 2>&1) || fail "ends in error where it $1" "${said}"
  lines=$(grep -c '^mycelium-node: ' <<<"${said}") || lines=0
  [[ "${said}" == "mycelium-node: ${here}/args $2, so the node starts with none of its words"$'\n'* &&
    "${lines}" == 1 && "${said}" == *$'\n'"${own}"$'\n'"${last}" ]] || fail "$1" "${said}"
  [[ -e mycelium-node.alone ]] || fail "leaves a node refused the bar's words unmarked, so no mend starts it again"
}
# The bar's file saying $2, the start names the word $3, shown as a shell
# would quote it, and the node is given none of the bar's words, else
# failing as $1 says.
refuses() {
  printf '%s\n' "$2" >args
  alone "$1" "says $3, which is no word the room bar may say"
}

five="--ssh-option IdentityFile=/var/lib/room-bar/link/key --ssh-option IdentitiesOnly=yes \
--ssh-option UserKnownHostsFile=/var/lib/room-bar/known_hosts \
--ssh-option StrictHostKeyChecking=yes --ssh-option BatchMode=yes"
takes "takes other than today's bar's words" \
  "--ssh-file /var/lib/room-bar/link/ssh-file ${five}"
takes "takes other than an older bar's siblings" \
  "--ssh mycelium@10.128.0.92 --ssh mycelium@10.0.0.1 --ssh mycelium@10.255.200.9 ${five}"

refuses "takes --worker-senses from the room bar" \
  "--ssh-option BatchMode=yes --worker-senses" "--worker-senses"
refuses "takes a sibling at a word shaped other than an address" \
  "--ssh mycelium@10.1.2.3x ${five}" "--ssh mycelium@10.1.2.3x"
refuses "takes a sibling at an address outside 10/8" \
  "--ssh mycelium@192.168.0.1 ${five}" "--ssh mycelium@192.168.0.1"
refuses "takes a sibling as an account other than mycelium" \
  "--ssh root@10.1.2.3 ${five}" "--ssh root@10.1.2.3"
refuses "takes an ssh option the bar never writes" \
  "--ssh-option ProxyCommand=sh" "--ssh-option ProxyCommand=sh"
refuses "takes a host key check other than strict" \
  "--ssh-option StrictHostKeyChecking=no" "--ssh-option StrictHostKeyChecking=no"
refuses "takes known hosts other than the bar's" \
  "--ssh-option UserKnownHostsFile=/tmp/k" "--ssh-option UserKnownHostsFile=/tmp/k"
refuses "takes a key other than the bar's" \
  "--ssh-option IdentityFile=/tmp/k" "--ssh-option IdentityFile=/tmp/k"
refuses "takes keys other than the bar's alone" \
  "--ssh-option IdentitiesOnly=no" "--ssh-option IdentitiesOnly=no"
refuses "takes an ssh that may ask" \
  "--ssh-option BatchMode=no" "--ssh-option BatchMode=no"
refuses "takes a sibling with words before its address" \
  "--ssh xmycelium@10.1.2.3 ${five}" "--ssh xmycelium@10.1.2.3"
refuses "takes a line ended as Windows ends one" \
  $'--ssh-option BatchMode=yes\r' "--ssh-option \$'BatchMode=yes\\r'"
refuses "takes a sibling with an option before its address" \
  "--ssh -oProxyCommand=x;mycelium@10.1.2.3" '--ssh -oProxyCommand=x\;mycelium@10.1.2.3'
refuses "takes a sibling at an address of more than four parts" \
  "--ssh mycelium@10.1.2.3.4 ${five}" "--ssh mycelium@10.1.2.3.4"
refuses "takes a sibling at an address with a part of four digits" \
  "--ssh mycelium@10.1234.1.1 ${five}" "--ssh mycelium@10.1234.1.1"
refuses "takes a sibling at an address with a part past 255" \
  "--ssh mycelium@10.999.1.1 ${five}" "--ssh mycelium@10.999.1.1"
refuses "takes a sibling at an address of fewer than four parts" \
  "--ssh mycelium@10.1.2 ${five}" "--ssh mycelium@10.1.2"
refuses "takes --senses from the room bar" \
  "--ssh-option BatchMode=yes --senses /tmp/x" "--senses /tmp/x"
refuses "takes a word broken by a carriage return unquoted" \
  $'--ssh-option\r BatchMode=yes' "\$'--ssh-option\\r' BatchMode=yes"
refuses "takes a siblings' file other than the bar's" \
  "--ssh-file /tmp/ssh-file" "--ssh-file /tmp/ssh-file"
refuses "takes a word with no value" "--ssh-option BatchMode=yes --ssh" "--ssh"
refuses "takes a word joined to its value" \
  "--ssh-option=BatchMode=yes" "--ssh-option=BatchMode=yes"
# Siblings of either shape missing any one of the five are named by it.
for shape in "from the bar's file:--ssh-file /var/lib/room-bar/link/ssh-file" \
  "by address:--ssh mycelium@10.1.2.3"; do
  for missing in IdentityFile=/var/lib/room-bar/link/key IdentitiesOnly=yes \
    UserKnownHostsFile=/var/lib/room-bar/known_hosts StrictHostKeyChecking=yes BatchMode=yes; do
    rest=" ${five} "
    rest=${rest/ --ssh-option "${missing}" / }
    printf '%s\n' "${shape#*:}${rest% }" >args
    alone "takes a sibling ${shape%%:*} without the ssh option ${missing%%=*}" \
      "names siblings without the ssh option ${missing%%=*}, which the room bar always gives"
  done
done
printf '%s\n' "--ssh mycelium@10.1.2.3" >args
alone "takes a sibling by address without the bar's ssh options" \
  "names siblings without the ssh option IdentityFile, which the room bar always gives"
printf '%s\n' "--ssh-file /var/lib/room-bar/link/ssh-file --ssh-file /var/lib/room-bar/link/ssh-file ${five}" >args
alone "takes the bar's siblings' file twice" \
  "says --ssh-file twice, which the room bar never writes"
printf '%s\n' "--ssh-file /var/lib/room-bar/link/ssh-file --ssh-option BatchMode=yes" >args
alone "takes siblings without the bar's ssh options" \
  "names siblings without the ssh option IdentityFile, which the room bar always gives"
printf '%s\n' "--ssh-option BatchMode=yes" "--worker-senses x" >args
alone "takes a file of more than one line unsaid" \
  "holds more than one line, which the room bar never writes"
printf '%s\n' "--ssh-option BatchMode=yes" "" >args
alone "takes a file whose second line is blank unsaid" \
  "holds more than one line, which the room bar never writes"
printf '%s\n' "--ssh-file /var/lib/room-bar/link/ssh-file ${five}" >honest
rm -f args
ln -s honest args
alone "takes the bar's file through a link" "is a link, which the room bar never writes"
rm -f args
mkdir args
alone "takes a folder for the bar's file unsaid" "is no regular file, which the room bar never writes"
rmdir args
mkfifo args
alone "takes a fifo for the bar's file unsaid" "is no regular file, which the room bar never writes"
rm -f args
cp honest args
chmod 000 args
alone "takes a file it can't read unsaid" "can't be read, so its words can't be judged"
rm -f args
takes "takes the bar's words again after a refusal" "$(<honest)"
# Where its runtime folder can't be written, a refused start says the mark
# could not be kept, and a clean one leaves the mark it can't remove; the
# node starts either way.
mkdir closed
chmod 555 closed
printf '%s\n' "--ssh-option ProxyCommand=sh" >args
said=$("${starts[@]:0:3}" XDG_RUNTIME_DIR="${here}/closed" "${starts[@]:4}" 2>&1) ||
  fail "ends in error where it can't mark a node refused the bar's words" "${said}"
[[ "${said}" == *"${here}/closed/mycelium-node.alone could not be kept"*$'\n'"${own}"$'\n'"${last}" ]] ||
  fail "starts a node it can't mark alone unsaid" "${said}"
chmod 755 closed
: >closed/mycelium-node.alone
chmod 555 closed
cp honest args
said=$("${starts[@]:0:3}" XDG_RUNTIME_DIR="${here}/closed" "${starts[@]:4}" 2>&1) ||
  fail "ends in error where it can't let a node's mark go" "${said}"
[[ "${said}" == *$'\n'"${own}"$'\n'* ]] || fail "takes no words where it can't let a node's mark go" "${said}"
chmod 755 closed
rm -rf closed
rm -f args honest
echo "the node's start takes only the room bar's words"
